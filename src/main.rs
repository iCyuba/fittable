use axum::{Router, routing::get};
use chrono::Duration;
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::data::CalendarData;

pub mod auth;
pub mod data;
pub mod ical;
pub mod json;
pub mod query;
pub mod ratelimit;
pub mod route;

const RATE_LIMIT: usize = 5;
const TTL: Duration = Duration::minutes(30);

#[tokio::main]
async fn main() {
    let data = CalendarData::new(TTL, RATE_LIMIT);

    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer())
        .init();

    let app = Router::new()
        .route("/", get(route::calendar))
        .layer(TraceLayer::new_for_http())
        .with_state(data);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
