use std::sync::Arc;

use axum::http::HeaderValue;
use chrono::Duration;
use moka::future::Cache;
use reqwest::{Client, header::ACCEPT};
use thiserror::Error;
use tokio::sync::Mutex;
use tracing::{debug, info, warn};

use crate::{
    auth::Credentials,
    ical::Calendar,
    json::Fittable,
    ratelimit::{RateLimit, RateLimitError},
};

#[derive(Clone)]
pub struct CalendarData {
    reqwest: Client,
    ratelimit: Arc<Mutex<RateLimit>>,
    cache: Cache<Credentials, Arc<Calendar>>,
}

#[derive(Debug, Error, Clone, Copy)]
pub enum CalendarDataError {
    #[error(transparent)]
    RateLimit(#[from] RateLimitError),

    #[error("sirius returned 4xx response")]
    UserError,

    #[error("sirius returned an invalid response")]
    ServerError,
}

impl CalendarData {
    pub fn new(ttl: Duration, rate_limit: usize) -> Self {
        CalendarData {
            reqwest: Client::new(),
            ratelimit: Arc::new(Mutex::new(RateLimit::new(rate_limit, ttl))),
            cache: Cache::builder()
                .time_to_live(ttl.abs().to_std().unwrap())
                .build(),
        }
    }

    pub async fn get(&self, auth: Credentials) -> Result<Arc<Calendar>, CalendarDataError> {
        debug!(user = &auth.username, "get calendar data");

        let url = format!(
            "https://sirius.fit.cvut.cz/api/v1/people/{user}/events?access_token={token}&from=1970-01-01T00:00:00.000Z&limit=1000&include=courses,teachers,schedule_exceptions&deleted=true",
            user = &auth.username,
            token = &auth.token
        );

        let entry = self
            .cache
            .entry(auth)
            .or_try_insert_with(self.fetch(url))
            .await
            .map_err(|e| *e)?;

        if !entry.is_fresh() {
            debug!("fetched from cache")
        }

        Ok(entry.into_value())
    }

    async fn fetch(&self, url: String) -> Result<Arc<Calendar>, CalendarDataError> {
        self.ratelimit.lock().await.try_use()?;

        info!("fetching fresh data");

        let res = self
            .reqwest
            .get(url)
            .header(ACCEPT, HeaderValue::from_static("application/json"))
            .send()
            .await;

        let data: Fittable = match res {
            Ok(res) => {
                if res.status().is_client_error() {
                    return Err(CalendarDataError::UserError);
                }

                if res.status().is_server_error() {
                    return Err(CalendarDataError::ServerError);
                }

                res.json()
                    .await
                    .map_err(|_| CalendarDataError::ServerError)?
            }

            Err(err) => {
                warn!(err = %&err.without_url());

                return Err(CalendarDataError::UserError);
            }
        };

        debug!("fetched");

        Ok(Arc::new(Calendar::from(data)))
    }
}
