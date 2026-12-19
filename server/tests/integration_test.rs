use server;
use surrealdb::Surreal;
use surrealdb::engine::remote::ws::Ws;
use surrealdb::opt::auth::Root;

#[tokio::test]
async fn test_server() -> surrealdb::Result<()> {
    let db = Surreal::new::<Ws>("127.0.0.1:8080").await?;

    db.signin(Root {
        username: "root".to_string(),
        password: "root".to_string(),
    })
    .await?;

    db.use_ns("test").use_db("test_db").await?;

    let _app = server::build_app(db);

    Ok(())
}
