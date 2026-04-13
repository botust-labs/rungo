use database::utils::DbId;
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum UserActionType {
    Like,
    Save,
    View,
    Subscribe,
    Dislike,
    Share,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserAction {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<database::utils::ObjectId>,
    
    #[serde(rename = "userId")]
    pub user_id: DbId,
    
    #[serde(rename = "targetId")]
    pub target_id: DbId,
    
    #[serde(rename = "actionType")]
    pub action_type: UserActionType,
    
    #[serde(rename = "createdAt", with = "database::utils::datetime")]
    pub created_at: DateTime<Utc>,
}
