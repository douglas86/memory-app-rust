//! Axum Server used for generating API endpoints to serve iced toolkit and surreal db.
//!
//! Receives incoming requests from a zero copy framework like rkyv and serializes it for database storage.

use axum::Router;
use surrealdb::Surreal;
use surrealdb::engine::remote::ws::Ws;
use surrealdb::opt::auth::Root;

// All separate files are imported here
mod memories;

/// Main entry to axum
#[tokio::main]
async fn main() -> surrealdb::Result<()> {
    // Define your database connection
    let db = Surreal::new::<Ws>("127.0.0.1:8080").await?;

    // login into the database
    db.signin(Root {
        username: "root".to_string(),
        password: "root".to_string(),
    })
    .await?;

    // Sets the active namespace and database connections to main
    db.use_ns("main").use_db("main").await?;

    // Define all routes for the application sharing db with all connections
    let app = Router::new()
        .nest("/api/memories", memories::memories())
        .with_state(db);

    // Run server and listen on port specified
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    println!("listening on {}", listener.local_addr()?);
    axum::serve(listener, app).await?;

    // This is only reached when the server is shutdown correctly
    Ok(())
}
