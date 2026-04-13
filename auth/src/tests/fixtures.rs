//! Test Fixtures and Test Data Builders
//!
//! Provides reusable test data builders following the Builder pattern.
//! These fixtures make tests more readable and maintainable.

use chrono::Utc;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: String,
    pub email: String,
    pub username: String,
    pub first_name: String,
    pub last_name: String,
    pub phone: String,
    pub password_hash: String,
    pub created_at: chrono::DateTime<Utc>,
    pub is_verified: bool,
    pub last_login: Option<chrono::DateTime<Utc>>,
    pub is_active: bool,
}

pub struct UserBuilder {
    id: String,
    email: String,
    username: String,
    first_name: String,
    last_name: String,
    phone: String,
    password_hash: String,
    created_at: chrono::DateTime<Utc>,
    is_verified: bool,
    last_login: Option<chrono::DateTime<Utc>>,
    is_active: bool,
}

impl UserBuilder {
    pub fn new() -> Self {
        let timestamp = Utc::now().timestamp_millis();
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            email: format!("test_{}@example.com", timestamp),
            username: format!("test_user_{}", timestamp),
            first_name: "Test".to_string(),
            last_name: "User".to_string(),
            phone: format!("+2547420{:05}", timestamp % 100000),
            password_hash: "hash_SecurePass@123".to_string(),
            created_at: Utc::now(),
            is_verified: false,
            last_login: None,
            is_active: true,
        }
    }

    pub fn with_email(mut self, email: &str) -> Self {
        self.email = email.to_string();
        self
    }

    pub fn with_username(mut self, username: &str) -> Self {
        self.username = username.to_string();
        self
    }

    pub fn with_phone(mut self, phone: &str) -> Self {
        self.phone = phone.to_string();
        self
    }

    pub fn with_verified(mut self, verified: bool) -> Self {
        self.is_verified = verified;
        self
    }

    pub fn with_last_login(mut self, last_login: chrono::DateTime<Utc>) -> Self {
        self.last_login = Some(last_login);
        self
    }

    pub fn with_active(mut self, active: bool) -> Self {
        self.is_active = active;
        self
    }

    pub fn with_password_hash(mut self, hash: &str) -> Self {
        self.password_hash = hash.to_string();
        self
    }

    pub fn build(self) -> User {
        User {
            id: self.id,
            email: self.email,
            username: self.username,
            first_name: self.first_name,
            last_name: self.last_name,
            phone: self.phone,
            password_hash: self.password_hash,
            created_at: self.created_at,
            is_verified: self.is_verified,
            last_login: self.last_login,
            is_active: self.is_active,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PasswordResetToken {
    pub id: String,
    pub user_id: String,
    pub token: String,
    pub expires_at: chrono::DateTime<Utc>,
    pub used_at: Option<chrono::DateTime<Utc>>,
}

pub struct PasswordResetTokenBuilder {
    id: String,
    user_id: String,
    token: String,
    expires_at: chrono::DateTime<Utc>,
    used_at: Option<chrono::DateTime<Utc>>,
}

impl PasswordResetTokenBuilder {
    pub fn new(user_id: &str) -> Self {
        use std::time::Duration;

        Self {
            id: uuid::Uuid::new_v4().to_string(),
            user_id: user_id.to_string(),
            token: format!("token_{}", uuid::Uuid::new_v4()),
            expires_at: Utc::now() + Duration::hours(24),
            used_at: None,
        }
    }

    pub fn with_used(mut self) -> Self {
        self.used_at = Some(Utc::now());
        self
    }

    pub fn with_expired(mut self) -> Self {
        use std::time::Duration;
        self.expires_at = Utc::now() - Duration::hours(1);
        self
    }

    pub fn build(self) -> PasswordResetToken {
        PasswordResetToken {
            id: self.id,
            user_id: self.user_id,
            token: self.token,
            expires_at: self.expires_at,
            used_at: self.used_at,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginAttempt {
    pub id: String,
    pub user_id: Option<String>,
    pub email: String,
    pub success: bool,
    pub ip_address: String,
    pub attempted_at: chrono::DateTime<Utc>,
    pub failure_reason: Option<String>,
}

pub struct LoginAttemptBuilder {
    id: String,
    user_id: Option<String>,
    email: String,
    success: bool,
    ip_address: String,
    attempted_at: chrono::DateTime<Utc>,
    failure_reason: Option<String>,
}

impl LoginAttemptBuilder {
    pub fn new(email: &str) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            user_id: Some(uuid::Uuid::new_v4().to_string()),
            email: email.to_string(),
            success: true,
            ip_address: "127.0.0.1".to_string(),
            attempted_at: Utc::now(),
            failure_reason: None,
        }
    }

    pub fn failed(mut self, reason: &str) -> Self {
        self.success = false;
        self.failure_reason = Some(reason.to_string());
        self
    }

    pub fn with_ip(mut self, ip: &str) -> Self {
        self.ip_address = ip.to_string();
        self
    }

    pub fn build(self) -> LoginAttempt {
        LoginAttempt {
            id: self.id,
            user_id: self.user_id,
            email: self.email,
            success: self.success,
            ip_address: self.ip_address,
            attempted_at: self.attempted_at,
            failure_reason: self.failure_reason,
        }
    }
}

// Pre-built fixtures for common test scenarios
pub mod presets {
    use super::*;

    /// Admin user with verified email and active status
    pub fn admin_user() -> User {
        UserBuilder::new()
            .with_email("admin@example.com")
            .with_username("admin")
            .with_verified(true)
            .build()
    }

    /// Regular user with verified email
    pub fn verified_user() -> User {
        UserBuilder::new()
            .with_verified(true)
            .build()
    }

    /// Unverified user (newly registered)
    pub fn unverified_user() -> User {
        UserBuilder::new()
            .with_verified(false)
            .build()
    }

    /// Deactivated user
    pub fn inactive_user() -> User {
        UserBuilder::new()
            .with_active(false)
            .build()
    }

    /// User with recent login
    pub fn user_with_recent_login() -> User {
        UserBuilder::new()
            .with_last_login(Utc::now())
            .build()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_user_builder() {
        let user = UserBuilder::new()
            .with_email("custom@example.com")
            .with_verified(true)
            .build();

        assert_eq!(user.email, "custom@example.com");
        assert!(user.is_verified);
    }

    #[test]
    fn test_password_reset_token_builder() {
        let token = PasswordResetTokenBuilder::new("user123")
            .build();

        assert_eq!(token.user_id, "user123");
        assert!(token.used_at.is_none());
    }
}
