use axum::Router;
use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::get;
use surrealdb::Surreal;
use surrealdb::engine::remote::ws::Client;
use surrealdb::types::{Datetime, RecordId, SurrealValue, Uuid};

#[derive(Debug, SurrealValue)]
struct DataBase {
    title: String,
    image: Vec<u8>,
    description: String,
    tags: Vec<String>,
    created_at: Datetime,
}

#[derive(Debug, SurrealValue)]
struct Record {
    id: RecordId,
}

pub fn memories() -> Router<Surreal<Client>> {
    Router::new().route("/", get(fetch_record).post(create_record))
}

async fn fetch_record() -> &'static str {
    "hello world"
}

async fn create_record(
    State(db): State<Surreal<Client>>,
) -> Result<StatusCode, (StatusCode, String)> {
    let id = Uuid::new_v7();
    let created: Option<DataBase> = db
        .create(("Memories", id))
        .content(DataBase {
            title: "Database".to_string(),
            image: Vec::new(),
            description: "description".to_string(),
            tags: Vec::new(),
            created_at: Datetime::now(),
        })
        .await
        .map_err(|err| (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()))?;

    dbg!(created);

    Ok(StatusCode::CREATED)
}
