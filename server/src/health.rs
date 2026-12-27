use axum::Router;
use axum::http::StatusCode;
use axum::routing::get;
use surrealdb::Surreal;
use surrealdb::engine::remote::ws::Client;

pub fn health() -> Router<Surreal<Client>> {
    Router::new().route("/", get(health_check))
}

async fn health_check() -> StatusCode {
    StatusCode::OK
}
