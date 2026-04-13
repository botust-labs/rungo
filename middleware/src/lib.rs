//! Middleware types
//!
//! Provides cross-cutting concerns for the application including:
//! - JWT authentication and validation
//! - CORS configuration
//! - Security headers
//! - Rate limiting
//! - Session management
//! - Request logging and tracing
//! - Instrumentation for observability
//! - Multi-library logging with daily rotation

pub mod cors;
pub mod jwt;
pub mod rate_limit;
pub mod sessions;
pub mod logger;
pub mod multi_logger;
pub mod token_validation;
pub mod security;
pub mod instrumentation;
pub mod request_logging;

// Re-export tracing for convenience (module acts as a namespace)
pub use actix_cors::Cors;
pub use cors::CorsConfig;
pub use jwt::{Claims, JwtClaims, JwtConfig, JwtMiddleware};
pub use rate_limit::{RateLimitConfig, RateLimiter};
pub use sessions::{SessionConfig, SessionData, SessionStore};
pub use multi_logger::{MultiLibraryLogger, init_multi_library_logging};
pub use token_validation::{ExtractedTokenInfo, TokenValidationError, validate_token_extraction};
pub use security::SecurityHeaders;
pub use instrumentation::TracingMiddleware;
pub use request_logging::RequestLoggingMiddleware;

// Re-export commonly used types for convenience
pub use tracing_appender;
pub use tracing_subscriber;

/// Convenience re-export of tracing macros and types for use with middleware namespace
pub mod tracing {
    pub use ::tracing::*;
}
