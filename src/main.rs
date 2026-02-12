use axum::{Router, routing::get};

pub mod ical;
pub mod json;
pub mod query;
pub mod route;

#[tokio::main]
async fn main() {
    let app = Router::new().route("/", get(route::calendar));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
