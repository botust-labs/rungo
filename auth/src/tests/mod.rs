//! Auth Module Integration Tests
//!
//! Comprehensive test suite covering:
//! - User registration and authentication
//! - Password management
//! - Token handling
//! - Error scenarios and edge cases
//! - Concurrency and performance
//! - Security validations

#[cfg(test)]
pub mod auth_integration;

#[cfg(test)]
pub mod fixtures;

#[cfg(test)]
pub mod helpers;

#[cfg(test)]
pub mod error_cases;

#[cfg(test)]
pub mod integration_tests;

// Re-export commonly used test utilities for convenience
#[cfg(test)]
pub use helpers::{TestDb, TestUserHelper, PasswordHelper, EmailHelper, TokenHelper, TimingHelper};

#[cfg(test)]
pub use fixtures::{UserBuilder, PasswordResetTokenBuilder, LoginAttemptBuilder, presets};