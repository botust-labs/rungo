//! Payments - Unified Payment Gateway System

pub mod config;
pub mod distribution;
pub mod gateway;
pub mod providers;
pub mod subscription;
pub mod types;

// Use external utils crate (imported as a crate dependency)
use middleware::logger;

// Initialize logging for payments crate
pub fn init_logging() {
    let _guard = logger::init_with_level("payments", "info");
    middleware::tracing::info!("Payments module initialized...");
}

// Re-export logging utilities for convenience
pub use middleware::tracing::{debug, error, info, trace, warn};

// Re-export key types
pub use config::{PaymentConfig, ProviderConfig};
pub use distribution::{Payout, PayoutDestination, WalletBalance};
pub use gateway::PaymentGateway;
pub use subscription::{BillingInterval, Subscription, SubscriptionPlan};
pub use types::{
    Amount, Customer, PaymentIntent, PaymentMethod, PaymentProvider, PaymentStatus, RefundRequest,
    RefundResult,
};

