//! Test Helpers and Utilities
//!
//! Provides common test setup, database initialization, and cleanup utilities.
//! These helpers reduce boilerplate and ensure consistent test environment.

use mongodb::{Client, Database, Collection};
use chrono::Utc;
use uuid::Uuid;

/// Test database configuration and setup
pub struct TestDb {
    pub db: Database,
    pub db_name: String,
}

impl TestDb {
    /// Create a new test database with unique name
    pub async fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let client = Client::with_uri_str("mongodb://localhost:27017").await?;

        // Generate unique database name
        let timestamp = Utc::now().timestamp_millis();
        let db_name = format!("test_auth_{}_{}", timestamp, Uuid::new_v4().to_string()[0..8].to_string());

        let db = client.database(&db_name);

        // Setup collections and indexes
        Self::setup_indexes(&db).await?;

        Ok(TestDb { db, db_name })
    }

    /// Setup database indexes for auth collections
    pub async fn setup_indexes(db: &Database) -> Result<(), Box<dyn std::error::Error>> {
        // Users collection - unique email index
        let users = db.collection::<mongodb::bson::Document>("users");
        let email_index = mongodb::IndexModel::builder()
            .keys(mongodb::bson::doc! { "email": 1 })
            .options(
                mongodb::options::IndexOptions::builder()
                    .unique(true)
                    .build()
            )
            .build();

        let _ = users.create_index(email_index, None).await;

        // Users collection - username index
        let username_index = mongodb::IndexModel::builder()
            .keys(mongodb::bson::doc! { "username": 1 })
            .options(
                mongodb::options::IndexOptions::builder()
                    .unique(true)
                    .build()
            )
            .build();

        let _ = users.create_index(username_index, None).await;

        // Password reset tokens collection - token index
        let tokens = db.collection::<mongodb::bson::Document>("password_reset_tokens");
        let token_index = mongodb::IndexModel::builder()
            .keys(mongodb::bson::doc! { "token": 1 })
            .options(
                mongodb::options::IndexOptions::builder()
                    .unique(true)
                    .build()
            )
            .build();

        let _ = tokens.create_index(token_index, None).await;

        // Password reset tokens - TTL index for auto-cleanup
        let ttl_index = mongodb::IndexModel::builder()
            .keys(mongodb::bson::doc! { "expires_at": 1 })
            .options(
                mongodb::options::IndexOptions::builder()
                    .expire_after(std::time::Duration::from_secs(0))
                    .build()
            )
            .build();

        let _ = tokens.create_index(ttl_index, None).await;

        // Login attempts collection - index on email and timestamp
        let attempts = db.collection::<mongodb::bson::Document>("login_attempts");
        let email_time_index = mongodb::IndexModel::builder()
            .keys(mongodb::bson::doc! { "email": 1, "attempted_at": -1 })
            .build();

        let _ = attempts.create_index(email_time_index, None).await;

        Ok(())
    }

    /// Clear all collections (for cleanup between tests)
    pub async fn clear_all(&self) -> Result<(), Box<dyn std::error::Error>> {
        self.db.collection::<mongodb::bson::Document>("users").delete_many(
            mongodb::bson::doc! {},
            None,
        ).await?;

        self.db.collection::<mongodb::bson::Document>("password_reset_tokens").delete_many(
            mongodb::bson::doc! {},
            None,
        ).await?;

        self.db.collection::<mongodb::bson::Document>("login_attempts").delete_many(
            mongodb::bson::doc! {},
            None,
        ).await?;

        Ok(())
    }

    /// Drop the entire test database
    pub async fn cleanup(self) -> Result<(), Box<dyn std::error::Error>> {
        self.db.drop(None).await?;
        Ok(())
    }
}

impl Drop for TestDb {
    fn drop(&mut self) {
        // Cleanup will be handled explicitly in tests or via tokio runtime
    }
}

/// Test user creation helper
pub struct TestUserHelper;

impl TestUserHelper {
    /// Create a test user in database
    pub async fn create_user(
        db: &Database,
        email: &str,
        username: &str,
        password_hash: &str,
    ) -> Result<String, Box<dyn std::error::Error>> {
        let users: Collection<mongodb::bson::Document> = db.collection("users");
        let user_id = Uuid::new_v4().to_string();

        let user_doc = mongodb::bson::doc! {
            "_id": &user_id,
            "email": email,
            "username": username,
            "password_hash": password_hash,
            "first_name": "Test",
            "last_name": "User",
            "phone": "+254742123456",
            "created_at": Utc::now().to_rfc3339(),
            "is_verified": false,
            "is_active": true,
        };

        users.insert_one(user_doc, None).await?;

        Ok(user_id)
    }

    /// Get user by email
    pub async fn get_user_by_email(
        db: &Database,
        email: &str,
    ) -> Result<Option<mongodb::bson::Document>, Box<dyn std::error::Error>> {
        let users: Collection<mongodb::bson::Document> = db.collection("users");
        let user = users.find_one(mongodb::bson::doc! { "email": email }, None).await?;
        Ok(user)
    }

    /// Verify user email
    pub async fn verify_user(
        db: &Database,
        user_id: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let users: Collection<mongodb::bson::Document> = db.collection("users");
        users.update_one(
            mongodb::bson::doc! { "_id": user_id },
            mongodb::bson::doc! { "$set": { "is_verified": true } },
            None,
        ).await?;
        Ok(())
    }
}

/// Test password helper
pub struct PasswordHelper;

impl PasswordHelper {
    /// Simple test password hashing (NOT for production)
    pub fn hash_test_password(password: &str) -> String {
        format!("hash_test_{}", password)
    }

    /// Verify test password hash (NOT for production)
    pub fn verify_test_password(password: &str, hash: &str) -> bool {
        hash == format!("hash_test_{}", password)
    }

    /// Check password strength
    pub fn is_strong_password(password: &str) -> bool {
        password.len() >= 8
            && password.chars().any(|c| c.is_uppercase())
            && password.chars().any(|c| c.is_lowercase())
            && password.chars().any(|c| c.is_numeric())
            && password.chars().any(|c| !c.is_alphanumeric())
    }

    /// Generate random password
    pub fn generate_test_password() -> String {
        format!("TestPass@{}", Uuid::new_v4().to_string()[0..8].to_string())
    }
}

/// Test email helper
pub struct EmailHelper;

impl EmailHelper {
    /// Validate email format
    pub fn is_valid_email(email: &str) -> bool {
        email.contains('@')
            && email.len() > 5
            && email.len() < 254
            && email.split('@').count() == 2
            && !email.starts_with('@')
            && !email.ends_with('@')
    }

    /// Generate unique test email
    pub fn generate_test_email() -> String {
        format!("test_{}@example.com", Uuid::new_v4().to_string()[0..12].to_string())
    }

    /// Generate unique test username
    pub fn generate_test_username() -> String {
        format!("user_{}", Uuid::new_v4().to_string()[0..8].to_string())
    }
}

/// Test token helper
pub struct TokenHelper;

impl TokenHelper {
    /// Generate password reset token
    pub fn generate_reset_token() -> String {
        format!("reset_token_{}", Uuid::new_v4())
    }

    /// Generate verification token
    pub fn generate_verification_token() -> String {
        format!("verify_token_{}", Uuid::new_v4())
    }
}

/// Test timing utility
pub struct TimingHelper;

impl TimingHelper {
    /// Measure operation duration
    pub fn measure<F, T>(f: F) -> (T, std::time::Duration)
    where
        F: FnOnce() -> T,
    {
        let start = std::time::Instant::now();
        let result = f();
        let duration = start.elapsed();
        (result, duration)
    }

    /// Measure async operation duration
    pub async fn measure_async<F, T>(f: F) -> (T, std::time::Duration)
    where
        F: std::future::Future<Output = T>,
    {
        let start = std::time::Instant::now();
        let result = f.await;
        let duration = start.elapsed();
        (result, duration)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_password_validation() {
        assert!(PasswordHelper::is_strong_password("Test@1234"));
        assert!(!PasswordHelper::is_strong_password("weak"));
        assert!(!PasswordHelper::is_strong_password("NoSymbol123"));
    }

    #[test]
    fn test_email_validation() {
        assert!(EmailHelper::is_valid_email("test@example.com"));
        assert!(!EmailHelper::is_valid_email("notanemail"));
        assert!(!EmailHelper::is_valid_email("@example.com"));
    }

    #[test]
    fn test_token_generation() {
        let token1 = TokenHelper::generate_reset_token();
        let token2 = TokenHelper::generate_reset_token();
        assert_ne!(token1, token2);
    }

    #[test]
    fn test_timing() {
        let (result, duration) = TimingHelper::measure(|| {
            std::thread::sleep(std::time::Duration::from_millis(10));
            42
        });

        assert_eq!(result, 42);
        assert!(duration.as_millis() >= 9);
    }
}
