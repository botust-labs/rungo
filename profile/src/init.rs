//! Profile Module Initialization

use crate::store::profile_store::DynProfileStore;
use crate::store::user_action_store::DynUserActionStore;
use crate::store::database::mongo_profile_store::MongoProfileStore;
use crate::store::database::mongo_user_action_store::MongoUserActionStore;
use crate::state::ProfileAppState;
use mongodb::sync::Database;
use std::sync::Arc;

pub fn init(db: &Database) -> ProfileAppState {
    let profiles = Arc::new(
        MongoProfileStore::new(db.collection("profiles"))
    ) as DynProfileStore;

    let actions = Arc::new(
        MongoUserActionStore::new(db.collection("user_actions"))
    ) as DynUserActionStore;
    
    middleware::tracing::info!("Profile database stores initialized");
    
    ProfileAppState::new(profiles, actions)
}
