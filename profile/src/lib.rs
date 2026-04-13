//! User Profile Management Library
//!
//! Handles extended user information, preferences, and personas 
//! separate from core authentication.

pub mod models;
pub mod store;
pub mod handler;
pub mod routes;
pub mod init;
pub mod state;

// Use external utils crate (imported as a crate dependency)
use middleware::logger;

// Initialize logging for profile crate
pub fn init_logging() {
    let _guard = logger::init_with_level("profile", "info");
    middleware::tracing::info!("Profile module initialized...");
}

// Re-export logging utilities for convenience
pub use middleware::tracing::{debug, error, info, trace, warn};

pub use models::profile::{Profile, UserPreferences, BillingAddress, VerificationStatus};
pub use store::profile_store::ProfileStore;
pub use store::database::mongo_profile_store::MongoProfileStore;

