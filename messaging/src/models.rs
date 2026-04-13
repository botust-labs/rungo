use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use database::utils::DbId;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Notification {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<DbId>,
    
    #[serde(serialize_with = "database::utils::serialize_id_as_string")]
    pub user_id: DbId,
    
    pub title: String,
    pub message: String,
    
    #[serde(rename = "type")]
    pub notification_type: NotificationType,
    
    pub payload: Option<serde_json::Value>,
    
    pub is_read: bool,
    
    #[serde(with = "database::utils::datetime")]
    pub created_at: DateTime<Utc>,
    
    #[serde(with = "database::utils::datetime::option")]
    pub read_at: Option<DateTime<Utc>>,
    
    pub link: Option<String>,
    pub icon: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum NotificationType {
    System,
    Agency,
    Listing,
    Video,
    Payment,
    Inquiry,
}

impl Notification {
    pub fn new(user_id: DbId, title: impl Into<String>, message: impl Into<String>, n_type: NotificationType) -> Self {
        Self {
            id: None,
            user_id,
            title: title.into(),
            message: message.into(),
            notification_type: n_type,
            payload: None,
            is_read: false,
            created_at: Utc::now(),
            read_at: None,
            link: None,
            icon: None,
        }
    }

    pub fn with_link(mut self, link: impl Into<String>) -> Self {
        self.link = Some(link.into());
        self
    }

    pub fn with_payload(mut self, payload: serde_json::Value) -> Self {
        self.payload = Some(payload);
        self
    }
}
