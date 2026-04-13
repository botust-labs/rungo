//! User model
use chrono::{DateTime, Utc, Duration};
use database::utils::ObjectId;
use serde::{Deserialize, Serialize};

/// User model - stored in database
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id:             ObjectId,
    pub email:          Option<String>,
    pub password_hash:  String,

    pub phone:          Option<String>,
    pub username:       Option<String>,
    #[serde(rename =    "firstName")]
    pub first_name:     Option<String>,
     #[serde(rename =   "lastName")]
    pub last_name:      Option<String>,
    #[serde(rename =    "image")]
    pub avatar_url:     Option<String>,

    #[serde(rename =    "isActive")]
    pub is_active:      bool,
    
    #[serde(rename =    "isVerified")]
    pub is_verified:    bool,
    pub login_attempts: i32,
    #[serde(with = "database::utils::datetime::option")]
    pub locked_until:   Option<DateTime<Utc>>,
    #[serde(with = "database::utils::datetime")]
    pub created_at:     DateTime<Utc>,
    #[serde(with = "database::utils::datetime::option")]
    pub updated_at:     Option<DateTime<Utc>>,
    #[serde(with = "database::utils::datetime::option")]
    pub last_login:     Option<DateTime<Utc>>,
}

impl User {
    pub fn is_locked(&self) -> bool {
        if let Some(locked_until) = self.locked_until {
            return locked_until > chrono::Utc::now();
        }
        false
    }

    pub fn is_verfied(&self) -> bool {
        self.is_verified
    }

    pub fn is_verified_method(&self) -> bool {
        self.is_verified
    }

    pub fn is_active(&self) -> bool {
        self.is_active
    }

    pub fn verify_user(&mut self) {
        self.is_verified = true
    }

    /// Check if user can attempt login
    /// Returns true if user is NOT locked and IS active
    pub fn can_attempt_login(&self) -> bool {
        self.is_active && !self.is_locked()
    }

    pub fn lock_user(&mut self, lock_threshold: i32, lock_duration_secs: i64) {
        self.login_attempts += 1;

        if self.login_attempts >= lock_threshold {
            self.locked_until = Some(chrono::Utc::now() + Duration::seconds(lock_duration_secs));
        }
    }

    pub fn reset_failed_attempts(&mut self) {
        self.login_attempts = 0;
        self.locked_until = None;
    }
}

/// User response DTO
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserResponse {
    pub id:             String,
    pub email:          Option<String>,
    pub phone:          Option<String>,
    pub username:       Option<String>,
    #[serde(rename =    "firstName")]
    pub first_name:     Option<String>,
    #[serde(rename =    "lastName")]
    pub last_name:      Option<String>,
    #[serde(rename =    "image")]
    pub avatar_url:     Option<String>,
    #[serde(rename =    "isActive")]
    pub is_active:      bool,
    #[serde(rename =    "isVerified")]
    pub is_verified:    bool,
    #[serde(rename =    "createdAt")]
    pub created_at:     DateTime<Utc>,
    #[serde(rename =    "updatedAt")]
    pub updated_at:     Option<DateTime<Utc>>,
    #[serde(rename =    "lastLogin")]
    pub last_login:     Option<DateTime<Utc>>,
}

impl From<User> for UserResponse {
    fn from(user: User) -> Self {
        Self {
            id:             user.id.to_string(),
            email:          user.email,
            phone:          user.phone,
            username:       user.username,
            first_name:     user.first_name,
            last_name:      user.last_name,
            avatar_url:     user.avatar_url,
            is_active:      user.is_active,
            is_verified:    user.is_verified,
            created_at:     user.created_at,
            updated_at:     user.updated_at,
            last_login:     user.last_login,
        }
    }
}

/// User creation input
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateUserInput {
    pub email:    Option<String>,
    pub phone:    Option<String>,
    pub password: String,
}

/// User update input
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateUserInput {
    pub email:      Option<String>,
    pub phone:      Option<String>,
    pub username:   Option<String>,
    pub first_name: Option<String>,
    pub last_name:  Option<String>,
    #[serde(rename = "image")]
    pub avatar_url:  Option<String>,
}
