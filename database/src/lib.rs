//! # Database Module
//!
//! Provides MongoDB database connection and initialization for the application.
//!
//! This module handles:
//! - Connection lifecycle management
//! - Database configuration and pooling
//! - Collection references
//! - Common database utilities and datetime handling
//! - Database type conversions (ObjectId, etc.)
//!
//! ## Features
//!
//! - **Connection Pooling**: Configurable connection pool with min/max connections
//! - **Automatic Reconnection**: Handles transient connection failures
//! - **Type Safety**: Strong typing for MongoDB IDs and objects
//! - **Datetime Handling**: Chrono integration and custom datetime serialization
//!
//! ## Usage
//!
//! ```rust,ignore
//! use database::init::{DatabaseConfig, init_database};
//!
//! // Initialize database connection
//! let config = DatabaseConfig::new("mongodb://localhost:27017", "Rungo");
//! let db = init_database(config).expect("Failed to connect");
//!
//! // Get a collection
//! let users_collection = db.database().collection::<User>("users");
//!
//! // Insert document
//! users_collection.insert_one(user_doc, None)?;
//! ```
//!
//! ## Connection Pool Configuration
//!
//! The default pool settings are:
//! - **Min connections**: 1
//! - **Max connections**: 10
//! - **Connection timeout**: 30 seconds
//!
//! Customize using the builder pattern:
//!
//! ```rust,ignore
//! let config = DatabaseConfig::new("...", "...")
//!     .with_pool(20, 5)     // Max 20, Min 5 connections
//!     .with_timeout(60);    // 60 second timeout
//! ```
//!
//! ## Production Recommendations
//!
//! - **Connection Pool**: For production, use max_connections=20-50 depending on load
//! - **Timeouts**: Increase timeout for high-latency networks
//! - **Replication**: Use MongoDB replica sets for high availability
//! - **Backups**: Enable automatic backups with proper retention policies
//! - **Indexes**: Ensure all frequently queried fields are indexed
//! - **Monitoring**: Monitor connection pool utilization and query performance
//!
//! ## ACID Transactions
//!
//! MongoDB 4.0+ supports multi-document ACID transactions. Use for operations
//! that must be atomic:
//!
//! ```rust,ignore
//! // Transactions require replica sets
//! let session = client.start_session(None).await?;
//! session.start_transaction(None).await?;
//! // Perform operations
//! session.commit_transaction().await?;
//! ```
//!
//! ## Error Handling
//!
//! Database operations return `DbResult<T>` which is `Result<T, Error>`.
//! Common error scenarios:
//! - Connection failures: Automatic retry with backoff
//! - Query errors: Bubble up with context
//! - Serialization errors: Include field name and type info

pub mod init;
pub mod mongo;
pub mod utils;

// Use external utils crate (imported as a crate dependency)
use middleware::logger;

/// Initialize logging for database crate
pub fn init_logging() {
    let _guard = logger::init_with_level("database", "info");
    middleware::tracing::info!("Database module initialized...");
}

// Re-export logging utilities for convenience
pub use middleware::tracing::{debug, error, info, trace, warn};

