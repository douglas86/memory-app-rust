use axum::Router;
use axum::routing::get;

pub fn memories() -> Router {
    Router::new().route("/", get(|| async { "hello world" }))
}
