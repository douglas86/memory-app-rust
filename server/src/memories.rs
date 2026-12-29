//! Memories Component
//!
//! Provides the endpoints for storing form data to database

use axum::Router;
use axum::body::Bytes;
use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::get;
use shared::from_bytes;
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

// #[derive(Archive, Serialize, Deserialize, Debug, Clone)]
// pub struct CreateMemory {
//     pub id: [u8; 16],
//     pub title: String,
//     pub image: Vec<u8>,
//     pub description: String,
//     pub tags: Vec<String>,
//     pub created_at: i64,
// }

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
    // let archived: TransferData = rkyv::from_bytes::<TransferData, Error>(&bytes)
    //     .map_err(|err| (StatusCode::BAD_REQUEST, err.to_string()))?;
    let archived = from_bytes(&bytes).map_err(|err| (StatusCode::BAD_REQUEST, err.to_string()))?;
    let id = Uuid::from(uuid::Uuid::from_bytes(archived.id)); // reconstruct id from bytes array for DB
    // Create the data in the database
    let _created: Option<DataBase> = db // Takes in the Database to return the data saved to DB
        .create(("Memories", id))
        .content(DataBase {
            title: archived.title,
            image: archived.image,
            description: archived.description,
            tags: archived.tags,
            created_at: Datetime::from_timestamp(
                archived.created_at.div_euclid(1_000),
                (archived.created_at.rem_euclid(1_000) as u32) * 1_000_000,
            )
            .ok_or_else(|| (StatusCode::BAD_REQUEST, "Invalid Timestamp".to_string()))?,
        })
        .await
        .map_err(|err| (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()))?;

    // Once data has been created return 201 http code
    Ok(StatusCode::CREATED)
}
