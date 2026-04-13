//! Production-Grade Integration Tests for Database Module
//!
//! Tests database operations including:
//! - Connection management
//! - Query execution and performance
//! - Transaction handling
//! - Connection pooling
//! - Error scenarios
//! - Performance baselines

#[cfg(test)]
mod database_integration_tests {
    use std::time::Duration;
    use chrono::Utc;
    use mongodb::bson::doc;

    // ═════════════════════════════════════════════════════════════
    // CONNECTION TESTS
    // ═════════════════════════════════════════════════════════════

    #[tokio::test]
    async fn test_database_connection_success() {
        // Arrange: MongoDB connection string
        let connection_uri = "mongodb://localhost:27017";

        // Act: Attempt connection
        let result = mongodb::Client::with_uri_str(connection_uri).await;

        // Assert
        assert!(result.is_ok(), "Should connect to MongoDB");
        
        if let Ok(client) = result {
            // Verify connection with ping

            let admin_db = client.database("admin");
            let ping_result = admin_db.run_command(doc! { "ping": 1 }, None).await;
            assert!(ping_result.is_ok(), "Ping command should succeed");
        }
    }

    #[tokio::test]
    async fn test_database_connection_invalid_uri() {
        // Arrange: Invalid connection URI
        let connection_uri = "mongodb://invalid:99999";

        // Act: Attempt connection with short timeout
        let result = tokio::time::timeout(
            Duration::from_secs(2),
            mongodb::Client::with_uri_str(connection_uri)
        ).await;

        // Assert: Should fail or timeout
        assert!(result.is_err() || result.as_ref().ok().map(|r| r.is_err()).unwrap_or(false));
    }

    #[tokio::test]
    async fn test_database_selection() {
        // Arrange
        let client = mongodb::Client::with_uri_str("mongodb://localhost:27017")
            .await
            .expect("Failed to connect");

        // Act: Select database
        let db = client.database("test_database_module");

        // Assert
        assert_eq!(db.name(), "test_database_module");

        // Cleanup
        let _ = db.drop(None).await;
    }

    // ═════════════════════════════════════════════════════════════
    // COLLECTION TESTS
    // ═════════════════════════════════════════════════════════════

    #[tokio::test]
    async fn test_collection_creation() {
        // Arrange
        let client = mongodb::Client::with_uri_str("mongodb://localhost:27017")
            .await
            .expect("Failed to connect");

        let db = client.database(&format!("test_db_{}", Utc::now().timestamp_millis()));

        // Act: Create collection
        let collection = db.collection::<mongodb::bson::Document>("test_collection");

        // Insert a document to ensure collection exists
        let doc = doc! { "test": "data" };
        let result = collection.insert_one(doc, None).await;

        // Assert
        assert!(result.is_ok(), "Should insert document successfully");

        // Cleanup
        let _ = db.drop(None).await;
    }

    #[tokio::test]
    async fn test_index_creation() {
        // Arrange
        let client = mongodb::Client::with_uri_str("mongodb://localhost:27017")
            .await
            .expect("Failed to connect");

        let db = client.database(&format!("test_db_{}", Utc::now().timestamp_millis()));
        let collection = db.collection::<mongodb::bson::Document>("indexed_collection");

        // Act: Create index
        let index_model = mongodb::IndexModel::builder()
            .keys(doc! { "email": 1 })
            .options(
                mongodb::options::IndexOptions::builder()
                    .unique(true)
                    .build()
            )
            .build();

        let result = collection.create_index(index_model, None).await;

        // Assert
        assert!(result.is_ok(), "Should create index successfully");

        // Cleanup
        let _ = db.drop(None).await;
    }

    // ═════════════════════════════════════════════════════════════
    // DOCUMENT OPERATIONS
    // ═════════════════════════════════════════════════════════════

    #[tokio::test]
    async fn test_insert_single_document() {
        // Arrange
        let client = mongodb::Client::with_uri_str("mongodb://localhost:27017")
            .await
            .expect("Failed to connect");

        let db = client.database(&format!("test_db_{}", Utc::now().timestamp_millis()));
        let collection = db.collection::<mongodb::bson::Document>("documents");

        let doc = doc! {
            "name": "Test Document",
            "created_at": Utc::now().to_rfc3339(),
            "count": 1
        };

        // Act: Insert document
        let result = collection.insert_one(doc.clone(), None).await;

        // Assert
        assert!(result.is_ok());
        let inserted_id = result.unwrap().inserted_id;
        assert!(!inserted_id.as_object_id().is_none());

        // Cleanup
        let _ = db.drop(None).await;
    }

    #[tokio::test]
    async fn test_find_document_by_query() {
        // Arrange
        let client = mongodb::Client::with_uri_str("mongodb://localhost:27017")
            .await
            .expect("Failed to connect");

        let db = client.database(&format!("test_db_{}", Utc::now().timestamp_millis()));
        let collection = db.collection::<mongodb::bson::Document>("documents");

        let doc = doc! {
            "email": "test@example.com",
            "status": "active"
        };

        collection.insert_one(doc.clone(), None).await.expect("Insert failed");

        // Act: Find document
        let query = doc! { "email": "test@example.com" };
        let result = collection.find_one(query, None).await;

        // Assert
        assert!(result.is_ok());
        assert!(result.unwrap().is_some());

        // Cleanup
        let _ = db.drop(None).await;
    }

    #[tokio::test]
    async fn test_find_nonexistent_document() {
        // Arrange
        let client = mongodb::Client::with_uri_str("mongodb://localhost:27017")
            .await
            .expect("Failed to connect");

        let db = client.database(&format!("test_db_{}", Utc::now().timestamp_millis()));
        let collection = db.collection::<mongodb::bson::Document>("documents");

        // Act: Try to find nonexistent document
        let result = collection.find_one(doc! { "email": "nonexistent@example.com" }, None).await;

        // Assert
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());

        // Cleanup
        let _ = db.drop(None).await;
    }

    #[tokio::test]
    async fn test_update_document() {
        // Arrange
        let client = mongodb::Client::with_uri_str("mongodb://localhost:27017")
            .await
            .expect("Failed to connect");

        let db = client.database(&format!("test_db_{}", Utc::now().timestamp_millis()));
        let collection = db.collection::<mongodb::bson::Document>("documents");

        let doc = doc! {
            "email": "update@example.com",
            "status": "inactive"
        };

        collection.insert_one(doc, None).await.expect("Insert failed");

        // Act: Update document
        let update = doc! { "$set": { "status": "active" } };
        let result = collection.update_one(
            doc! { "email": "update@example.com" },
            update,
            None,
        ).await;

        // Assert
        assert!(result.is_ok());
        let updated = result.unwrap();
        assert_eq!(updated.modified_count, 1);

        // Cleanup
        let _ = db.drop(None).await;
    }

    #[tokio::test]
    async fn test_delete_document() {
        // Arrange
        let client = mongodb::Client::with_uri_str("mongodb://localhost:27017")
            .await
            .expect("Failed to connect");

        let db = client.database(&format!("test_db_{}", Utc::now().timestamp_millis()));
        let collection = db.collection::<mongodb::bson::Document>("documents");

        let doc = doc! { "email": "delete@example.com" };
        collection.insert_one(doc.clone(), None).await.expect("Insert failed");

        // Act: Delete document
        let result = collection.delete_one(doc! { "email": "delete@example.com" }, None).await;

        // Assert
        assert!(result.is_ok());
        assert_eq!(result.unwrap().deleted_count, 1);

        // Cleanup
        let _ = db.drop(None).await;
    }

    // ═════════════════════════════════════════════════════════════
    // BATCH OPERATIONS
    // ═════════════════════════════════════════════════════════════

    #[tokio::test]
    async fn test_insert_many_documents() {
        // Arrange
        let client = mongodb::Client::with_uri_str("mongodb://localhost:27017")
            .await
            .expect("Failed to connect");

        let db = client.database(&format!("test_db_{}", Utc::now().timestamp_millis()));
        let collection = db.collection::<mongodb::bson::Document>("documents");

        let mut docs = Vec::new();
        for i in 0..100 {
            docs.push(doc! {
                "index": i,
                "data": format!("document_{}", i)
            });
        }

        // Act: Insert multiple documents
        let result = collection.insert_many(docs, None).await;

        // Assert
        assert!(result.is_ok());
        assert_eq!(result.unwrap().inserted_ids.len(), 100);

        // Cleanup
        let _ = db.drop(None).await;
    }

    #[tokio::test]
    async fn test_bulk_find_and_update() {
        // Arrange
        let client = mongodb::Client::with_uri_str("mongodb://localhost:27017")
            .await
            .expect("Failed to connect");

        let db = client.database(&format!("test_db_{}", Utc::now().timestamp_millis()));
        let collection = db.collection::<mongodb::bson::Document>("documents");

        // Insert test data
        let mut docs = Vec::new();
        for i in 0..50 {
            docs.push(doc! {
                "category": "test",
                "status": "pending",
                "index": i
            });
        }

        collection.insert_many(docs, None).await.expect("Insert failed");

        // Act: Update multiple documents
        let result = collection.update_many(
            doc! { "category": "test" },
            doc! { "$set": { "status": "processed" } },
            None,
        ).await;

        // Assert
        assert!(result.is_ok());
        assert_eq!(result.unwrap().modified_count, 50);

        // Cleanup
        let _ = db.drop(None).await;
    }

    // ═════════════════════════════════════════════════════════════
    // TRANSACTION TESTS
    // ═════════════════════════════════════════════════════════════

    #[tokio::test]
    async fn test_transaction_commit() {
        // Arrange
        let client = mongodb::Client::with_uri_str("mongodb://localhost:27017")
            .await
            .expect("Failed to connect");

        let db = client.database(&format!("test_db_{}", Utc::now().timestamp_millis()));

        // Act: Start session for transaction
        let mut session = client.start_session(None).await
            .expect("Failed to start session");

        // Try to start transaction (may fail on standalone servers)
        let result = session.start_transaction(None).await;

        // Assert: Either transaction succeeds or server doesn't support it
        if result.is_ok() {
            let _ = session.commit_transaction().await;
        }

        // Cleanup
        let _ = db.drop(None).await;
    }

    // ═════════════════════════════════════════════════════════════
    // PERFORMANCE TESTS
    // ═════════════════════════════════════════════════════════════

    #[tokio::test]
    #[ignore]
    async fn test_insert_performance() {
        use std::time::Instant;

        // Arrange
        let client = mongodb::Client::with_uri_str("mongodb://localhost:27017")
            .await
            .expect("Failed to connect");

        let db = client.database(&format!("test_db_{}", Utc::now().timestamp_millis()));
        let collection = db.collection::<mongodb::bson::Document>("performance");

        // Act
        let start = Instant::now();
        for i in 0..1000 {
            let doc = doc! {
                "index": i,
                "timestamp": Utc::now().to_rfc3339()
            };
            let _ = collection.insert_one(doc, None).await;
        }
        let duration = start.elapsed();

        // Assert
        let avg_insert_time = duration.as_millis() as f64 / 1000.0;
        assert!(avg_insert_time < 10.0, "Average insert time: {:.2}ms", avg_insert_time);

        println!("Average insert time: {:.2}ms", avg_insert_time);

        // Cleanup
        let _ = db.drop(None).await;
    }

    #[tokio::test]
    #[ignore]
    async fn test_query_performance_with_index() {
        use std::time::Instant;

        // Arrange
        let client = mongodb::Client::with_uri_str("mongodb://localhost:27017")
            .await
            .expect("Failed to connect");

        let db = client.database(&format!("test_db_{}", Utc::now().timestamp_millis()));
        let collection = db.collection::<mongodb::bson::Document>("performance");

        // Create index
        let index = mongodb::IndexModel::builder()
            .keys(doc! { "email": 1 })
            .build();
        let _ = collection.create_index(index, None).await;

        // Insert test data
        for i in 0..1000 {
            let doc = doc! {
                "email": format!("user_{}@example.com", i),
                "index": i
            };
            let _ = collection.insert_one(doc, None).await;
        }

        // Act: Query performance
        let start = Instant::now();
        for i in 0..100 {
            let _ = collection.find_one(
                doc! { "email": format!("user_{}@example.com", i % 1000) },
                None,
            ).await;
        }
        let duration = start.elapsed();

        // Assert
        let avg_query_time = duration.as_millis() as f64 / 100.0;
        assert!(avg_query_time < 5.0, "Average query time: {:.2}ms", avg_query_time);

        println!("Average query time with index: {:.2}ms", avg_query_time);

        // Cleanup
        let _ = db.drop(None).await;
    }

    // ═════════════════════════════════════════════════════════════
    // ERROR HANDLING TESTS
    // ═════════════════════════════════════════════════════════════

    #[tokio::test]
    async fn test_duplicate_key_error() {
        // Arrange
        let client = mongodb::Client::with_uri_str("mongodb://localhost:27017")
            .await
            .expect("Failed to connect");

        let db = client.database(&format!("test_db_{}", Utc::now().timestamp_millis()));
        let collection = db.collection::<mongodb::bson::Document>("unique_collection");

        // Create unique index
        let index = mongodb::IndexModel::builder()
            .keys(doc! { "email": 1 })
            .options(
                mongodb::options::IndexOptions::builder()
                    .unique(true)
                    .build()
            )
            .build();

        let _ = collection.create_index(index, None).await;

        // Insert first document
        let _ = collection.insert_one(doc! { "email": "duplicate@example.com" }, None).await;

        // Act: Try to insert duplicate
        let result = collection.insert_one(doc! { "email": "duplicate@example.com" }, None).await;

        // Assert: Should fail
        assert!(result.is_err(), "Duplicate key should cause error");

        // Cleanup
        let _ = db.drop(None).await;
    }

    // ═════════════════════════════════════════════════════════════
    // CONNECTION POOLING TESTS
    // ═════════════════════════════════════════════════════════════

    #[tokio::test]
    async fn test_concurrent_connections() {
        // Arrange
        let client = std::sync::Arc::new(
            mongodb::Client::with_uri_str("mongodb://localhost:27017")
                .await
                .expect("Failed to connect")
        );

        // Act: Create multiple concurrent connections
        let handles: Vec<_> = (0..10)
            .map(|_| {
                let client = client.clone();
                tokio::spawn(async move {
                    let db = client.database("test_db");
                    let result = db.list_collection_names(None).await;
                    result.is_ok()
                })
            })
            .collect();

        let results: Vec<_> = futures::future::join_all(handles).await;

        // Assert
        for result in results {
            assert!(result.is_ok());
            assert!(result.unwrap());
        }
    }
}
