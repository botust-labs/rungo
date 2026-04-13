pub mod models;
pub mod store;
pub mod service;
pub mod handler;
pub mod routes;
pub mod utils;

// Use external utils crate (imported as a crate dependency)
use middleware::logger;

// Initialize logging for contact-us crate
pub fn init_logging() {
    let _guard = logger::init_with_level("contact-us", "info");
    middleware::tracing::info!("Contact-us module initialized...");
}

// Re-export logging utilities for convenience
pub use middleware::tracing::{debug, error, info, trace, warn};

