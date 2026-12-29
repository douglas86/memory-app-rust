mod tests {
    use axum::Router;
    use axum::http::StatusCode;
    use shared::{TransferData, to_bytes};
    use surrealdb::Surreal;
    use surrealdb::engine::remote::ws::{Client, Ws};
    use surrealdb::opt::auth::Root;
    use surrealdb::types::Datetime;
    use tower::ServiceExt;
    use uuid::Uuid;

    async fn create_connection_pool() -> (Router, Surreal<Client>) {
        let db = Surreal::new::<Ws>("127.0.0.1:8080")
            .await
            .expect("Could not create db");

        db.signin(Root {
            username: "root".to_string(),
            password: "root".to_string(),
        })
        .await
        .expect("Sorry could not sign you in");

        db.use_ns("test")
            .use_db("test_db")
            .await
            .expect("Sorry could not use the test db");

        let app = server::build_app(db.clone());

        (app, db)
    }

    // Test to create a record in Surreal DB
    #[tokio::test]
    async fn test_create_record_201_created() -> surrealdb::Result<()> {
        let (app, _db) = create_connection_pool().await;
        let id = Uuid::now_v7().into_bytes();
        let memory = TransferData {
            id,
            title: "This is a title".to_string(),
            image: vec![5],
            description: "This is a description".to_string(),
            tags: vec!["This is a tag".to_string()],
            created_at: Datetime::now().timestamp_millis(),
        };

        let bytes = to_bytes(memory);

        // let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&memory).unwrap();
        let body = axum::body::Body::from(bytes.unwrap().to_vec());
        let request = axum::http::Request::builder()
            .method("POST")
            .uri("/api/memories")
            .body(body)
            .unwrap();

        // wait on the response from /api/memories endpoint
        let response = app.oneshot(request).await.unwrap();

        // assertion check must equal the created code and response status code
        // both should be 201 http status code
        assert_eq!(response.status(), StatusCode::CREATED);

        Ok(())
    }

    #[tokio::test]
    async fn test_create_record_400_bad_request() -> surrealdb::Result<()> {
        let (app, _db) = create_connection_pool().await;

        // test bad bytes received by server
        let body = axum::body::Body::from("This is a test");
        let request = axum::http::Request::builder()
            .method("POST")
            .uri("/api/memories")
            .body(body)
            .unwrap();

        let response = app.clone().oneshot(request).await.unwrap();

        // test timestamp is correct
        let id = Uuid::now_v7().into_bytes();
        let memory = TransferData {
            id,
            title: "This is a title".to_string(),
            image: vec![5],
            description: "This is a description".to_string(),
            tags: vec!["This is a tag".to_string()],
            created_at: i64::MAX,
        };
        // let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&memory).unwrap();
        let bytes = to_bytes(memory).unwrap();
        // let body = axum::body::Body::from(bytes.into_vec());
        let body = axum::body::Body::from(bytes.to_vec());
        let request_timestamp = axum::http::Request::builder()
            .method("POST")
            .uri("/api/memories")
            .body(body)
            .unwrap();

        let response_timestamp = app.oneshot(request_timestamp).await.unwrap();

        // test that if the data is in the incorrect format throws error
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        // test that if the timestamp is out of range throw an error
        assert_eq!(response_timestamp.status(), StatusCode::BAD_REQUEST);

        Ok(())
    }

    #[tokio::test]
    async fn test_create_record_500_internal_server_error() -> surrealdb::Result<()> {
        let (app, _db) = create_connection_pool().await;

        let id = Uuid::now_v7().into_bytes();
        let memory = TransferData {
            id,
            title: "This is a title".to_string(),
            image: vec![5],
            description: "This is a description".to_string(),
            tags: vec!["This is a tag".to_string()],
            created_at: Datetime::now().timestamp_millis(),
        };

        // let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&memory).unwrap();
        let bytes = to_bytes(memory).unwrap();

        let body = axum::body::Body::from(bytes.clone().to_vec());
        let request = axum::http::Request::builder()
            .method("POST")
            .uri("/api/memories")
            .body(body)
            .unwrap();

        let body_2 = axum::body::Body::from(bytes.to_vec());
        let request_2 = axum::http::Request::builder()
            .method("POST")
            .uri("/api/memories")
            .body(body_2)
            .unwrap();

        // wait on the response from /api/memories endpoint
        let response = app.clone().oneshot(request).await.unwrap();
        let response_2 = app.oneshot(request_2).await.unwrap();

        // test that record created first
        assert_eq!(response.status(), StatusCode::CREATED);
        // once created try inserted exact same id and server should throw error
        assert_eq!(response_2.status(), StatusCode::INTERNAL_SERVER_ERROR);

        Ok(())
    }
}
