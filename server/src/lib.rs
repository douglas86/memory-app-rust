use axum::Router;
use surrealdb::Surreal;
use surrealdb::engine::remote::ws::Client;

mod health;
pub mod memories;

pub fn build_app(db: Surreal<Client>) -> Router {
    Router::new()
        .nest("/api/memories", memories::memories())
        .nest("/health", health::health())
        .with_state(db)
}
