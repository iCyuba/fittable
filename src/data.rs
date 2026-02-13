use std::sync::Arc;

use chrono::Duration;
use moka::future::Cache;
use tokio::{fs::read_to_string, sync::Mutex, time::sleep};
use tracing::{debug, info};
use uuid::Uuid;

use crate::{
    auth::Credentials,
    ical::Calendar,
    json::Fittable,
    ratelimit::{RateLimit, RateLimitError},
};

#[derive(Clone)]
pub struct CalendarData {
    ratelimit: Arc<Mutex<RateLimit>>,
    cache: Cache<Uuid, Arc<Calendar>>,
}

impl CalendarData {
    pub fn new(ttl: Duration, rate_limit: usize) -> Self {
        CalendarData {
            ratelimit: Arc::new(Mutex::new(RateLimit::new(rate_limit, ttl))),
            cache: Cache::builder()
                .time_to_live(ttl.abs().to_std().unwrap())
                .build(),
        }
    }

    pub async fn get(&self, auth: Credentials) -> Result<Arc<Calendar>, RateLimitError> {
        debug!(user = auth.username(), "get calendar data");

        let entry = self
            .cache
            .entry(auth.token())
            .or_try_insert_with(self.fetch(auth))
            .await
            .map_err(|e| *e)?;

        if !entry.is_fresh() {
            debug!("fetched from cache")
        }

        Ok(entry.into_value())
    }

    async fn fetch(&self, _auth: Credentials) -> Result<Arc<Calendar>, RateLimitError> {
        self.ratelimit.lock().await.try_use()?;

        info!("fetching fresh data");

        sleep(Duration::seconds(5).to_std().unwrap()).await;

        debug!("fetched");

        let data = read_to_string("data/cached/fittable.json").await.unwrap();
        let data: Fittable = serde_json::from_str(&data).unwrap();

        Ok(Arc::new(Calendar::from(data)))
    }
}
