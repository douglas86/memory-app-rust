//! Memories Component
//!
//! Provides the endpoints for storing form data to database

use axum::Router;
use axum::body::Bytes;
use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::get;
use rkyv::rancor::Error;
use rkyv::{Archive, Deserialize, Serialize};
use surrealdb::Surreal;
use surrealdb::engine::remote::ws::Client;
use surrealdb::types::{Datetime, SurrealValue, Uuid};

/// The database data is represented here
#[derive(Debug, SurrealValue)]
struct DataBase {
    title: String,
    image: Vec<u8>,
    description: String,
    tags: Vec<String>,
    created_at: Datetime,
}

#[derive(Archive, Serialize, Deserialize, Debug, Clone)]
pub struct CreateMemory {
    id: [u8; 16],
    title: String,
    image: Vec<u8>,
    description: String,
    tags: Vec<String>,
    created_at: i64,
}

/// All routing in this file gets done here
///
/// # Example
///
/// Hitting the endpoint /api/memories will come here
/// This file only has get and post for now
pub fn memories() -> Router<Surreal<Client>> {
    Router::new().route("/", get(fetch_record).post(create_record))
}

/// Fetch Records from database
///
/// This only prints the words hello world for now but will change later on
async fn fetch_record() -> &'static str {
    "hello world"
}

/// Creates Records in the database
///
/// Once this endpoint is hit it will use the DataBase struct to create entries in DB
async fn create_record(
    State(db): State<Surreal<Client>>,
    bytes: Bytes,
) -> Result<StatusCode, (StatusCode, String)> {
    let id = Uuid::new_v7(); // create an id uses the timestamp in microseconds
    let archived: CreateMemory = rkyv::from_bytes::<CreateMemory, Error>(&bytes)
        .map_err(|err| (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()))?;
    // Create the data in the database
    let created: Option<DataBase> = db // Takes in the Database to return the data saved to DB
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

    // Debugger used to return data created in DB
    dbg!(created);

    // Once data has been created return 201 http code
    Ok(StatusCode::CREATED)
}
