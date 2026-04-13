//! Input validation module
//!
//! Provides validation functions for common input types including:
//! - Email addresses
//! - Phone numbers
//! - URLs
//! - String lengths
//! - Numeric ranges
//! - UUID/ObjectId formats

use std::fmt;

/// Validation error type
#[derive(Debug, Clone)]
pub struct ValidationError {
    pub field: String,
    pub message: String,
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.field, self.message)
    }
}

impl std::error::Error for ValidationError {}

pub type ValidationResult<T> = Result<T, ValidationError>;

/// Email validation
pub fn validate_email(email: &str) -> ValidationResult<()> {
    const MAX_LENGTH: usize = 254;
    const MIN_LENGTH: usize = 5;

    if email.is_empty() {
        return Err(ValidationError {
            field: "email".to_string(),
            message: "Email cannot be empty".to_string(),
        });
    }

    if email.len() < MIN_LENGTH || email.len() > MAX_LENGTH {
        return Err(ValidationError {
            field: "email".to_string(),
            message: format!("Email must be between {} and {} characters", MIN_LENGTH, MAX_LENGTH),
        });
    }

    // Basic email format validation (RFC 5322 simplified)
    let parts: Vec<&str> = email.split('@').collect();
    if parts.len() != 2 {
        return Err(ValidationError {
            field: "email".to_string(),
            message: "Email must contain exactly one '@' symbol".to_string(),
        });
    }

    let (local, domain) = (parts[0], parts[1]);

    if local.is_empty() || local.len() > 64 {
        return Err(ValidationError {
            field: "email".to_string(),
            message: "Local part must be between 1 and 64 characters".to_string(),
        });
    }

    if domain.is_empty() || !domain.contains('.') {
        return Err(ValidationError {
            field: "email".to_string(),
            message: "Domain must contain at least one dot and be valid".to_string(),
        });
    }

    // Prevent common injection patterns
    if email.contains('\0') || email.contains('\n') || email.contains('\r') {
        return Err(ValidationError {
            field: "email".to_string(),
            message: "Email contains invalid characters".to_string(),
        });
    }

    Ok(())
}

/// Phone number validation (E.164 format: +1234567890 or variants)
pub fn validate_phone(phone: &str) -> ValidationResult<()> {
    if phone.is_empty() {
        return Err(ValidationError {
            field: "phone".to_string(),
            message: "Phone number cannot be empty".to_string(),
        });
    }

    // Remove common formatting characters
    let cleaned: String = phone
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '+' || *c == '-' || *c == '(' || *c == ')' || *c == ' ')
        .collect();

    let digits_only: String = cleaned.chars().filter(|c| c.is_ascii_digit()).collect();

    // Valid phone numbers should have 7-15 digits (E.164)
    if digits_only.len() < 7 || digits_only.len() > 15 {
        return Err(ValidationError {
            field: "phone".to_string(),
            message: "Phone number must contain between 7 and 15 digits".to_string(),
        });
    }

    Ok(())
}

/// String length validation
pub fn validate_length(field_name: &str, value: &str, min: usize, max: usize) -> ValidationResult<()> {
    let len = value.len();

    if len < min {
        return Err(ValidationError {
            field: field_name.to_string(),
            message: format!("Must be at least {} characters long", min),
        });
    }

    if len > max {
        return Err(ValidationError {
            field: field_name.to_string(),
            message: format!("Must be at most {} characters long", max),
        });
    }

    Ok(())
}

/// Non-empty string validation
pub fn validate_non_empty(field_name: &str, value: &str) -> ValidationResult<()> {
    if value.trim().is_empty() {
        return Err(ValidationError {
            field: field_name.to_string(),
            message: "Cannot be empty".to_string(),
        });
    }

    // Check for null bytes (NoSQL injection prevention)
    if value.contains('\0') {
        return Err(ValidationError {
            field: field_name.to_string(),
            message: "Contains invalid characters".to_string(),
        });
    }

    Ok(())
}

/// URL validation
pub fn validate_url(field_name: &str, url: &str) -> ValidationResult<()> {
    if url.is_empty() {
        return Err(ValidationError {
            field: field_name.to_string(),
            message: "URL cannot be empty".to_string(),
        });
    }

    // Must start with http:// or https://
    if !url.starts_with("http://") && !url.starts_with("https://") {
        return Err(ValidationError {
            field: field_name.to_string(),
            message: "URL must start with http:// or https://".to_string(),
        });
    }

    if url.len() > 2048 {
        return Err(ValidationError {
            field: field_name.to_string(),
            message: "URL must be less than 2048 characters".to_string(),
        });
    }

    // Prevent null bytes and other suspicious characters
    if url.contains('\0') || url.contains('\n') || url.contains('\r') {
        return Err(ValidationError {
            field: field_name.to_string(),
            message: "URL contains invalid characters".to_string(),
        });
    }

    Ok(())
}

/// MongoDB ObjectId validation (24 hex characters)
pub fn validate_object_id(field_name: &str, id: &str) -> ValidationResult<()> {
    if id.len() != 24 {
        return Err(ValidationError {
            field: field_name.to_string(),
            message: "ObjectId must be 24 hexadecimal characters".to_string(),
        });
    }

    if !id.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(ValidationError {
            field: field_name.to_string(),
            message: "ObjectId must contain only hexadecimal characters".to_string(),
        });
    }

    Ok(())
}

/// UUID validation
pub fn validate_uuid(field_name: &str, uuid: &str) -> ValidationResult<()> {
    // Standard UUID format: 8-4-4-4-12
    if uuid.len() != 36 {
        return Err(ValidationError {
            field: field_name.to_string(),
            message: "UUID must be 36 characters long".to_string(),
        });
    }

    let parts: Vec<&str> = uuid.split('-').collect();
    if parts.len() != 5 {
        return Err(ValidationError {
            field: field_name.to_string(),
            message: "UUID format is invalid".to_string(),
        });
    }

    let expected_lengths = [8, 4, 4, 4, 12];
    for (i, part) in parts.iter().enumerate() {
        if part.len() != expected_lengths[i] {
            return Err(ValidationError {
                field: field_name.to_string(),
                message: "UUID format is invalid".to_string(),
            });
        }

        if !part.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(ValidationError {
                field: field_name.to_string(),
                message: "UUID must contain only hexadecimal characters".to_string(),
            });
        }
    }

    Ok(())
}

/// Numeric range validation
pub fn validate_range(field_name: &str, value: i64, min: i64, max: i64) -> ValidationResult<()> {
    if value < min || value > max {
        return Err(ValidationError {
            field: field_name.to_string(),
            message: format!("Must be between {} and {}", min, max),
        });
    }

    Ok(())
}

/// Numeric range validation for unsigned integers
pub fn validate_range_u32(field_name: &str, value: u32, min: u32, max: u32) -> ValidationResult<()> {
    if value < min || value > max {
        return Err(ValidationError {
            field: field_name.to_string(),
            message: format!("Must be between {} and {}", min, max),
        });
    }

    Ok(())
}

/// Prevent NoSQL injection patterns
pub fn validate_no_injection(field_name: &str, value: &str) -> ValidationResult<()> {
    // Check for common NoSQL injection patterns
    let dangerous_patterns = [
        "$where",
        "$regex",
        "$or",
        "$and",
        "$nor",
        "$not",
        "$exists",
        "$type",
        "$gt",
        "$gte",
        "$lt",
        "$lte",
        "$in",
        "$nin",
        "$eq",
        "$ne",
        "$elemMatch",
        "__proto__",
        "constructor",
        "prototype",
        "\\x00", // Null byte
    ];

    let lower_value = value.to_lowercase();
    for pattern in &dangerous_patterns {
        if lower_value.contains(pattern) {
            return Err(ValidationError {
                field: field_name.to_string(),
                message: "Contains suspicious patterns".to_string(),
            });
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_email() {
        assert!(validate_email("user@example.com").is_ok());
        assert!(validate_email("test.email+tag@domain.co.uk").is_ok());
    }

    #[test]
    fn test_invalid_email() {
        assert!(validate_email("invalid").is_err());
        assert!(validate_email("@example.com").is_err());
        assert!(validate_email("user@").is_err());
    }

    #[test]
    fn test_valid_phone() {
        assert!(validate_phone("1234567").is_ok());
        assert!(validate_phone("+1 (555) 123-4567").is_ok());
    }

    #[test]
    fn test_invalid_phone() {
        assert!(validate_phone("123").is_err());
        assert!(validate_phone("12345678901234567890").is_err());
    }

    #[test]
    fn test_valid_url() {
        assert!(validate_url("url", "https://example.com").is_ok());
        assert!(validate_url("url", "http://localhost:8080/path").is_ok());
    }

    #[test]
    fn test_invalid_url() {
        assert!(validate_url("url", "example.com").is_err());
        assert!(validate_url("url", "ftp://example.com").is_err());
    }

    #[test]
    fn test_object_id_validation() {
        let valid_id = "507f1f77bcf86cd799439011";
        let invalid_id = "invalid_id";
        
        assert!(validate_object_id("id", valid_id).is_ok());
        assert!(validate_object_id("id", invalid_id).is_err());
    }

    #[test]
    fn test_no_injection_patterns() {
        assert!(validate_no_injection("field", "normal text").is_ok());
        assert!(validate_no_injection("field", "$where: code").is_err());
        assert!(validate_no_injection("field", "__proto__").is_err());
    }
}
