use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use thiserror::Error;

use crate::{
    auth::Credentials,
    data::{CalendarData, CalendarDataError},
    ical::CalendarIterated,
    query::EventTypeQuery,
};

#[derive(Debug, Error)]
pub enum CalendarError {
    #[error(transparent)]
    Uuid(#[from] uuid::Error),

    #[error(transparent)]
    Data(#[from] CalendarDataError),
}

impl IntoResponse for CalendarError {
    fn into_response(self) -> Response {
        match self {
            CalendarError::Uuid(err) => (StatusCode::BAD_REQUEST, err.to_string()),

            CalendarError::Data(err) => (
                match err {
                    CalendarDataError::RateLimit(_) => StatusCode::TOO_MANY_REQUESTS,
                    CalendarDataError::UserError => StatusCode::BAD_REQUEST,
                    CalendarDataError::ServerError => StatusCode::INTERNAL_SERVER_ERROR,
                },
                err.to_string(),
            ),
        }
        .into_response()
    }
}

pub async fn calendar(
    auth: Credentials,
    data: State<CalendarData>,
    query: EventTypeQuery,
) -> Result<impl IntoResponse, CalendarError> {
    let cal = data.get(auth).await?;

    let cal = CalendarIterated {
        events: cal.events.iter().filter(|e| query[e.event_type]),
        calendar: &cal,
    };

    Ok(cal.into_response())
}
