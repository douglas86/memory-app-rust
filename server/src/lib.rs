use axum::Router;
use surrealdb::Surreal;
use surrealdb::engine::remote::ws::Client;

mod health;
pub mod memories;
mod root;

pub fn build_app(db: Surreal<Client>) -> Router {
    Router::new()
        .nest("/", root::root())
        .nest("/health", health::health())
        .nest("/api/memories", memories::memories())
        .with_state(db)
}
