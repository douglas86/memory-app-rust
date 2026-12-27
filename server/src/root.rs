use axum::Router;
use axum::http::StatusCode;
use axum::routing::get;
use surrealdb::Surreal;
use surrealdb::engine::remote::ws::Client;

pub fn root() -> Router<Surreal<Client>> {
    Router::new().route("/", get(home))
}

async fn home() -> StatusCode {
    StatusCode::OK
}
