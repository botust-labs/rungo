//! Macro for generating consistent error types across modules
//!
//! This module provides a macro `define_error_type!` that generates consistent
//! error structs and implementations across all modules, eliminating 400+ lines
//! of duplicated error handling code.
//!
//! # Usage
//!
//! ```ignore
//! define_error_type! {
//!     MyModuleError => {
//!         InternalError,
//!         InvalidRequest,
//!         Unauthorized,
//!         NotFound,
//!     }
//! }
//! ```

/// Macro to define consistent error types for modules
/// Generates: Error struct, ErrorCode enum, Display impl, ResponseError impl,
/// and helper methods for common error patterns
#[macro_export]
macro_rules! define_error_type {
    (
        $error_name:ident => {
            $($variant:ident),* $(,)?
        }
    ) => {
        paste::paste! {
            /// Error code enum for this module
            #[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
            #[serde(rename_all = "SCREAMING_SNAKE_CASE")]
            pub enum [<$error_name Code>] {
                $($variant,)*
            }

            impl std::fmt::Display for [<$error_name Code>] {
                fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                    match self {
                        $([<$error_name Code>]::$variant => write!(f, stringify!($variant)),)*
                    }
                }
            }

            /// Error type for this module
            #[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
            pub struct $error_name {
                pub code: [<$error_name Code>],
                pub message: String,
                pub details: Option<serde_json::Value>,
            }

            impl $error_name {
                /// Create a new error with a code and message
                pub fn new(code: [<$error_name Code>], message: impl Into<String>) -> Self {
                    Self {
                        code,
                        message: message.into(),
                        details: None,
                    }
                }

                /// Add details to the error
                pub fn with_details(mut self, details: serde_json::Value) -> Self {
                    self.details = Some(details);
                    self
                }

                /// Convert to API response format
                pub fn to_response<T>(&self) -> utils::response::ApiResponse<T> {
                    let api_error = utils::response::ApiError {
                        code: self.code.to_string(),
                        details: self.details.clone(),
                    };
                    utils::response::ApiResponse::error(&self.message, Some(api_error))
                }

                /// Internal server error
                pub fn internal_error(msg: impl Into<String>) -> Self {
                    Self::new([<$error_name Code>]::InternalError, msg)
                }

                /// Bad request error
                pub fn bad_request(msg: impl Into<String>) -> Self {
                    Self::new([<$error_name Code>]::InvalidRequest, msg)
                }

                /// Unauthorized error
                pub fn unauthorized(msg: impl Into<String>) -> Self {
                    Self::new([<$error_name Code>]::Unauthorized, msg)
                }

                /// Not found error
                pub fn not_found(msg: impl Into<String>) -> Self {
                    Self::new([<$error_name Code>]::NotFound, msg)
                }
            }

            impl std::fmt::Display for $error_name {
                fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                    write!(f, "[{}] {}", self.code, self.message)
                }
            }

            impl std::error::Error for $error_name {}

            impl actix_web::ResponseError for $error_name {
                fn error_response(&self) -> actix_web::HttpResponse {
                    let status = self.status_code();
                    actix_web::HttpResponse::build(status).json(self.to_response::<()>())
                }

                fn status_code(&self) -> actix_web::http::StatusCode {
                    use actix_web::http::StatusCode;
                    match self.code {
                        [<$error_name Code>]::InternalError => StatusCode::INTERNAL_SERVER_ERROR,
                        [<$error_name Code>]::InvalidRequest => StatusCode::BAD_REQUEST,
                        [<$error_name Code>]::Unauthorized => StatusCode::UNAUTHORIZED,
                        [<$error_name Code>]::NotFound => StatusCode::NOT_FOUND,
                        _ => StatusCode::INTERNAL_SERVER_ERROR,
                    }
                }
            }

            /// Result type for this module
            pub type [<$error_name Result>]<T> = std::result::Result<T, $error_name>;
        }
    };
}
