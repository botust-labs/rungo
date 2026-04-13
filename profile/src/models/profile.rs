//! User Profile Models
//!
//! Comprehensive models for user personas, security status, and platform behavior.

use database::utils::DbId;
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

/// Detailed User Profile
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Profile {
    #[serde(rename = "userId", serialize_with = "database::utils::serialize_id_as_string")]
    pub user_id: DbId,
    pub bio: Option<String>,
    #[serde(rename = "avatarUrl")]
    pub avatar_url: Option<String>,
    #[serde(rename = "displayName")]
    pub display_name: Option<String>,
    
    // Identity Verification (Trust Badges)
    pub verification: VerificationStatus,
    
    // Localization
    pub location: Option<String>,
    pub city: Option<String>,
    pub country: String, // Default "KE"
    pub timezone: String, // Default "Africa/Nairobi"
    
    // Commerce
    pub billing: Option<BillingAddress>,
    #[serde(rename = "memberSince", with = "database::utils::datetime")]
    pub member_since: DateTime<Utc>,
    
    // Preferences
    pub preferences: UserPreferences,
    
    // Timestamps
    #[serde(rename = "createdAt", with = "database::utils::datetime")]
    pub created_at: DateTime<Utc>,
    #[serde(rename = "updatedAt", with = "database::utils::datetime::option")]
    pub updated_at: Option<DateTime<Utc>>,
}

/// Verification levels for the platform sanctuary
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerificationStatus {
    #[serde(rename = "isEmailVerified")]
    pub is_email_verified: bool,
    #[serde(rename = "isPhoneVerified")]
    pub is_phone_verified: bool,
    #[serde(rename = "isIdVerified")]
    pub is_id_verified: bool,
    #[serde(rename = "verificationLevel")]
    pub level: i16, // 0 = Basic, 1 = Verified Guest, 2 = Trusted Agent, 3 = Agency Owner
}

/// Physical location for shipping or billing
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BillingAddress {
    pub street: String,
    pub city: String,
    pub region: String,
    pub postal_code: String,
    pub country: String,
}

/// Platform-wide personalization
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserPreferences {
    pub theme: String, // "system", "dark", "light"
    pub currency: String, // "KES", "USD", "UGX"
    pub language: String, // "en", "sw"
    #[serde(rename = "emailNotifications")]
    pub email_notifications: bool,
    #[serde(rename = "pushNotifications")]
    pub push_notifications: bool,
}

impl Default for UserPreferences {
    fn default() -> Self {
        Self {
            theme: "system".to_string(),
            currency: "KES".to_string(),
            language: "en".to_string(),
            email_notifications: true,
            push_notifications: true,
        }
    }
}

impl Default for VerificationStatus {
    fn default() -> Self {
        Self {
            is_email_verified: false,
            is_phone_verified: false,
            is_id_verified: false,
            level: 0,
        }
    }
}

/// Input for updating existing profile
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UpdateProfileInput {
    pub bio: Option<String>,
    #[serde(rename = "avatarUrl")]
    pub avatar_url: Option<String>,
    #[serde(rename = "displayName")]
    pub display_name: Option<String>,
    pub location: Option<String>,
    pub city: Option<String>,
    pub country: Option<String>,
    pub preferences: Option<UserPreferences>,
    pub billing: Option<BillingAddress>,
}
