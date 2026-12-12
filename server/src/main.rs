use axum::Router;
use surrealdb::Surreal;
use surrealdb::engine::remote::ws::Ws;
use surrealdb::opt::auth::Root;

mod memories;

#[tokio::main]
async fn main() -> surrealdb::Result<()> {
    let db = Surreal::new::<Ws>("127.0.0.1:8080").await?;

    db.signin(Root {
        username: "root".to_string(),
        password: "root".to_string(),
    })
    .await?;

    db.use_ns("main").use_db("main").await?;

    let app = Router::new()
        .nest("/api/memories", memories::memories())
        .with_state(db);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    println!("listening on {}", listener.local_addr()?);
    axum::serve(listener, app).await?;

    Ok(())
}
