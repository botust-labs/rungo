//! Configuration constants for sensitive runtime values
//!
//! All hardcoded magic numbers, words, and placeholders have been extracted here
//! to be loaded from environment variables. This prevents accidental commits of
//! credentials and allows configuration changes without code recompilation.

use dotenvy::from_filename;
use std::env;

/// Configuration error type
#[derive(Debug)]
pub struct ConstantsError {
    pub message: String,
}

impl std::fmt::Display for ConstantsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Constants Error: {}", self.message)
    }
}

impl std::error::Error for ConstantsError {}

pub type ConstantsResult<T> = Result<T, ConstantsError>;

/// Runtime constants loaded from environment
#[derive(Debug, Clone)]
pub struct RuntimeConstants {
    // Email Configuration
    pub email_from_address: String,
    pub email_noreply_address: String,
    
    // Authentication Timeouts (in seconds)
    pub password_reset_token_expiry: i64,       // Default: 600 (10 minutes)
    pub email_verification_expiry: i64,         // Default: 3600 (1 hour)
    pub oauth_code_expiry: i64,                 // Default: 600 (10 minutes)
    pub oauth_token_expiry: i64,                // Default: 3600 (1 hour)
    
    // Password Hashing
    pub bcrypt_cost: u32,                       // Default: 12 (security cost factor)
    
    // Rate Limiting
    pub max_login_attempts: i32,                // Default: 5
    pub account_lock_duration_secs: i64,        // Default: 900 (15 minutes)
    
    // Validation Constraints
    pub min_password_length: usize,             // Default: 8
    pub max_listing_title_length: usize,        // Default: 100
    pub max_listing_description_length: usize,  // Default: 5000
    pub max_agency_name_length: usize,          // Default: 100
    pub max_slug_length: usize,                 // Default: 100
    
    // Payload Limits (in bytes)
    pub max_json_payload_bytes: usize,          // Default: 10485760 (10MB)
    pub max_image_upload_bytes: usize,          // Default: 5242880 (5MB)
    pub max_video_upload_bytes: usize,          // Default: 104857600 (100MB)
    
    // Pagination
    pub default_page_size: u32,                 // Default: 20
    pub max_page_size: u32,                     // Default: 100
}

impl Default for RuntimeConstants {
    fn default() -> Self {
        Self {
            email_from_address: "noreply@Rungo.com".to_string(),
            email_noreply_address: "noreply@Rungo.com".to_string(),
            password_reset_token_expiry: 600,  // 10 minutes
            email_verification_expiry: 3600,   // 1 hour
            oauth_code_expiry: 600,            // 10 minutes
            oauth_token_expiry: 3600,          // 1 hour
            bcrypt_cost: 12,
            max_login_attempts: 5,
            account_lock_duration_secs: 900,   // 15 minutes
            min_password_length: 8,
            max_listing_title_length: 100,
            max_listing_description_length: 5000,
            max_agency_name_length: 100,
            max_slug_length: 100,
            max_json_payload_bytes: 10_485_760,  // 10MB
            max_image_upload_bytes: 5_242_880,   // 5MB
            max_video_upload_bytes: 104_857_600, // 100MB
            default_page_size: 20,
            max_page_size: 100,
        }
    }
}

impl RuntimeConstants {
    /// Load all constants from environment variables
    /// Falls back to sensible defaults for any missing variables
    pub fn from_env() -> Self {
        // Load env file if available
        let env_file = if cfg!(debug_assertions) {
            "app/.env.prod"
        } else {
            "app/.env.prod"
        };
        let _ = from_filename(env_file);

        let mut constants = Self::default();

        // Email Configuration
        if let Ok(val) = env::var("EMAIL_FROM_ADDRESS") {
            constants.email_from_address = val;
        }
        
        if let Ok(val) = env::var("EMAIL_NOREPLY_ADDRESS") {
            constants.email_noreply_address = val;
        }

        // Authentication Timeouts
        if let Ok(val) = env::var("PASSWORD_RESET_TOKEN_EXPIRY_SECS") {
            if let Ok(n) = val.parse() {
                constants.password_reset_token_expiry = n;
            }
        }

        if let Ok(val) = env::var("EMAIL_VERIFICATION_EXPIRY_SECS") {
            if let Ok(n) = val.parse() {
                constants.email_verification_expiry = n;
            }
        }

        if let Ok(val) = env::var("OAUTH_CODE_EXPIRY_SECS") {
            if let Ok(n) = val.parse() {
                constants.oauth_code_expiry = n;
            }
        }

        if let Ok(val) = env::var("OAUTH_TOKEN_EXPIRY_SECS") {
            if let Ok(n) = val.parse() {
                constants.oauth_token_expiry = n;
            }
        }

        // Password Hashing
        if let Ok(val) = env::var("BCRYPT_COST") {
            if let Ok(n) = val.parse() {
                // Ensure cost is between 4 and 31
                constants.bcrypt_cost = std::cmp::max(4, std::cmp::min(31, n));
            }
        }

        // Rate Limiting
        if let Ok(val) = env::var("MAX_LOGIN_ATTEMPTS") {
            if let Ok(n) = val.parse() {
                constants.max_login_attempts = n;
            }
        }

        if let Ok(val) = env::var("ACCOUNT_LOCK_DURATION_SECS") {
            if let Ok(n) = val.parse() {
                constants.account_lock_duration_secs = n;
            }
        }

        // Validation Constraints
        if let Ok(val) = env::var("MIN_PASSWORD_LENGTH") {
            if let Ok(n) = val.parse() {
                constants.min_password_length = n;
            }
        }

        if let Ok(val) = env::var("MAX_LISTING_TITLE_LENGTH") {
            if let Ok(n) = val.parse() {
                constants.max_listing_title_length = n;
            }
        }

        if let Ok(val) = env::var("MAX_LISTING_DESCRIPTION_LENGTH") {
            if let Ok(n) = val.parse() {
                constants.max_listing_description_length = n;
            }
        }

        if let Ok(val) = env::var("MAX_AGENCY_NAME_LENGTH") {
            if let Ok(n) = val.parse() {
                constants.max_agency_name_length = n;
            }
        }

        if let Ok(val) = env::var("MAX_SLUG_LENGTH") {
            if let Ok(n) = val.parse() {
                constants.max_slug_length = n;
            }
        }

        // Payload Limits
        if let Ok(val) = env::var("MAX_JSON_PAYLOAD_BYTES") {
            if let Ok(n) = val.parse() {
                constants.max_json_payload_bytes = n;
            }
        }

        if let Ok(val) = env::var("MAX_IMAGE_UPLOAD_BYTES") {
            if let Ok(n) = val.parse() {
                constants.max_image_upload_bytes = n;
            }
        }

        if let Ok(val) = env::var("MAX_VIDEO_UPLOAD_BYTES") {
            if let Ok(n) = val.parse() {
                constants.max_video_upload_bytes = n;
            }
        }

        // Pagination
        if let Ok(val) = env::var("DEFAULT_PAGE_SIZE") {
            if let Ok(n) = val.parse() {
                constants.default_page_size = n;
            }
        }

        if let Ok(val) = env::var("MAX_PAGE_SIZE") {
            if let Ok(n) = val.parse() {
                constants.max_page_size = n;
            }
        }

        constants
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_constants() {
        let c = RuntimeConstants::default();
        assert!(c.password_reset_token_expiry > 0);
        assert!(c.bcrypt_cost >= 4 && c.bcrypt_cost <= 31);
        assert!(c.max_login_attempts > 0);
        assert!(c.min_password_length > 0);
    }
}
