use crate::store::profile_store::DynProfileStore;
use crate::store::user_action_store::DynUserActionStore;

#[derive(Clone)]
pub struct ProfileAppState {
    pub profiles: DynProfileStore,
    pub actions: DynUserActionStore,
}

impl ProfileAppState {
    pub fn new(profiles: DynProfileStore, actions: DynUserActionStore) -> Self {
        Self { profiles, actions }
    }
}
