//! Trait for user profile persistence

use crate::models::profile::{Profile, UpdateProfileInput};
use database::utils::DbId;
use std::sync::Arc;

pub type ProfileResult<T> = Result<T, ProfileError>;

#[derive(Debug, PartialEq)]
pub enum ProfileError {
    NotFound,
    DatabaseError(String),
    InternalError(String),
}

pub trait ProfileStore: Send + Sync {
    /// Initial creation of a basic profile
    fn create(&self, user_id: &DbId) -> ProfileResult<Profile>;
    
    /// Find by User ID
    fn find_by_user_id(&self, user_id: &DbId) -> ProfileResult<Option<Profile>>;
    
    /// Update existing profile
    fn update(&self, user_id: &DbId, input: UpdateProfileInput) -> ProfileResult<Profile>;
    
    /// Delete whole profile
    fn delete(&self, user_id: &DbId) -> ProfileResult<()>;
}

pub type DynProfileStore = Arc<dyn ProfileStore>;
