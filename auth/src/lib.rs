//! # Authentication Module
//!
//! Provides comprehensive authentication and authorization functionality including:
//! - User registration and account management
//! - Secure login with JWT token generation
//! - Password reset flows with email verification
//! - Token refresh and session management
//! - Account lockout and brute-force protection
//! - Email verification workflows
//!
//! ## Key Features
//!
//! ### Password Security
//! - Argon2id password hashing (modern, GPU-resistant)
//! - Bcrypt fallback for compatibility
//! - Strong password requirements enforced
//! - Password reset with time-limited tokens
//!
//! ### Token Management
//! - JWT-based access tokens (short-lived, ~15-60 minutes)
//! - Refresh tokens for extended sessions (configurable, ~7 days)
//! - Token revocation on logout
//! - Automatic token expiry validation
//!
//! ### Account Security
//! - Login attempt tracking
//! - Account lockout after N failed attempts
//! - Email verification workflow
//! - Session revocation on suspicious activity
//!
//! ### API Endpoints
//!
//! - `POST /auth/signup` - Register new user
//! - `POST /auth/signin` - Login user
//! - `POST /auth/refresh-token` - Refresh JWT token
//! - `POST /auth/logout` - Logout user (revoke session)
//! - `POST /auth/forgot-password` - Request password reset
//! - `POST /auth/reset-password` - Complete password reset
//! - `POST /auth/change-password` - Change password for authenticated user
//! - `POST /auth/verify-email` - Verify email address
//!
//! ## Error Handling
//!
//! All authentication errors are returned in a consistent format:
//!
//! ```json
//! {
//!   "success": false,
//!   "message": "Invalid credentials",
//!   "error": {
//!     "code": "INVALID_CREDENTIALS",
//!     "details": null
//!   }
//! }
//! ```
//!
//! ## Security Considerations
//!
//! - All password operations use constant-time comparison to prevent timing attacks
//! - Tokens are hashed before storage (SHA256)
//! - Rate limiting should be applied to login/password reset endpoints
//! - Email addresses are case-insensitive to prevent enumeration
//! - Error messages don't leak whether user exists (except signup conflicts)

pub mod config;
pub mod handler;
pub mod models;
pub mod routes;
pub mod service;
pub mod store;
pub mod utils;
pub mod tests;

// Use external utils crate (imported as a crate dependency)
use middleware::logger;

/// Initialize logging for auth crate
pub fn init_logging() {
    let _guard = logger::init_with_level("auth", "info");
    middleware::tracing::info!("Auth module initialized...");
}

// Re-export logging utilities for convenience
pub use middleware::tracing::{debug, error, info, trace, warn};
