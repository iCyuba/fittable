use std::fs::read_to_string;

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};
use axum_extra::{
    TypedHeader,
    extract::Query,
    headers::{self, authorization::Basic},
};
use thiserror::Error;
use uuid::Uuid;

use crate::{
    ical::{Calendar, CalendarIterated},
    json::Fittable,
    query::{EventTypeMap, EventTypeQuery},
};

#[derive(Debug, Error)]
pub enum CalendarError {
    #[error(transparent)]
    Uuid(#[from] uuid::Error),
}

impl IntoResponse for CalendarError {
    fn into_response(self) -> Response {
        match self {
            CalendarError::Uuid(error) => {
                (StatusCode::BAD_REQUEST, error.to_string()).into_response()
            }
        }
    }
}

pub async fn calendar(
    auth: TypedHeader<headers::Authorization<Basic>>,
    query: Query<EventTypeMap>,
) -> Result<impl IntoResponse, CalendarError> {
    let token = Uuid::parse_str(auth.password())?;

    dbg!(auth.username());
    dbg!(token);

    let query = EventTypeQuery::from(query.0);

    let data = read_to_string("data/cached/fittable.json").unwrap();
    let data: Fittable = serde_json::from_str(&data).unwrap();

    let cal = Calendar::from(data);

    let cal = CalendarIterated {
        events: cal.events.iter().filter(|e| query[e.event_type]),
        calendar: &cal,
    };

    Ok(cal.into_response())
}
