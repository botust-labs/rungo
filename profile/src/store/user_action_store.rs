use crate::models::user_action::UserActionType;
use database::utils::DbId;
use std::sync::Arc;
use crate::store::profile_store::ProfileResult;

pub trait UserActionStore: Send + Sync {
    /// Record or toggle a user action (Like, Save, View, Subscribe)
    fn record_action(&self, user_id: &DbId, target_id: &DbId, action_type: UserActionType, undo: bool) -> ProfileResult<()>;
    
    /// Get all target IDs for a specific user and action type
    fn get_user_actions(&self, user_id: &DbId, action_type: UserActionType) -> ProfileResult<Vec<DbId>>;
    
    /// Check if a user has performed a specific action on a target
    fn has_acted(&self, user_id: &DbId, target_id: &DbId, action_type: UserActionType) -> ProfileResult<bool>;

    /// Clear all actions for a user and type (e.g. Clear History)
    fn clear_actions(&self, user_id: &DbId, action_type: UserActionType) -> ProfileResult<()>;
}

pub type DynUserActionStore = Arc<dyn UserActionStore>;
