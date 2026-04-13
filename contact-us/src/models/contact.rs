use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use database::utils::ObjectId;

/// Represents a contact request from a user.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ContactRequest {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id:         Option<ObjectId>,
    pub username:   String,
    pub email:      String,
    pub message:    String,
    pub source:     String,
    #[serde(default = "Utc::now")]
    pub created_at: DateTime<Utc>,
}

/// Request payload for creating a contact request.
#[derive(Debug, Deserialize)]
pub struct CreateContactRequest {
    pub username:   String,
    pub email:      String,
    pub message:    String,
    pub source:     String,
}


/// Response payload for creating and listing a contact request.
#[derive(Debug, Deserialize, Serialize)]
pub struct CreateContactResponse {
    pub username:   String,
    pub email:      String,
    pub message:    String,
    pub source:     String,
}