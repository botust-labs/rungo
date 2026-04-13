use crate::models::user_action::{UserAction, UserActionType};
use crate::store::user_action_store::UserActionStore;
use crate::store::profile_store::{ProfileResult, ProfileError};
use database::utils::DbId;
use mongodb::bson::{doc, oid};
use mongodb::sync::Collection;
use chrono::Utc;

pub struct MongoUserActionStore {
    collection: Collection<UserAction>,
}

impl MongoUserActionStore {
    pub fn new(collection: Collection<UserAction>) -> Self {
        Self { collection }
    }
}

impl UserActionStore for MongoUserActionStore {
    fn record_action(&self, user_id: &DbId, target_id: &DbId, action_type: UserActionType, undo: bool) -> ProfileResult<()> {
        let user_bson_oid = oid::ObjectId::from_bytes(user_id.as_bytes().clone());
        let target_bson_oid = oid::ObjectId::from_bytes(target_id.as_bytes().clone());
        
        // Use strings for identifiers in the doc to be consistent with how profile stores them sometimes, 
        // but $in helps handle both. Actually we'll stick to ObjectId where possible.
        let filter = doc! {
            "userId": user_bson_oid,
            "targetId": target_bson_oid,
            "actionType": mongodb::bson::to_bson(&action_type).unwrap()
        };

        if undo {
            self.collection
                .delete_one(filter, None)
                .map_err(|e| ProfileError::DatabaseError(e.to_string()))?;
        } else {
            // Use upsert to avoid duplicates for non-stackable actions (like/save)
            // For "View" (History), we might want to allow duplicates or update the timestamp.
            // Let's update timestamp for View, upsert for others.
            
            let update = doc! {
                "$set": {
                    "createdAt": Utc::now()
                },
                "$setOnInsert": {
                    "userId": user_bson_oid,
                    "targetId": target_bson_oid,
                    "actionType": mongodb::bson::to_bson(&action_type).unwrap()
                }
            };
            
            let options = mongodb::options::UpdateOptions::builder().upsert(true).build();
            
            self.collection
                .update_one(filter, update, options)
                .map_err(|e| ProfileError::DatabaseError(e.to_string()))?;
        }

        Ok(())
    }

    fn get_user_actions(&self, user_id: &DbId, action_type: UserActionType) -> ProfileResult<Vec<DbId>> {
        let user_bson_oid = oid::ObjectId::from_bytes(user_id.as_bytes().clone());
        let filter = doc! {
            "userId": user_bson_oid,
            "actionType": mongodb::bson::to_bson(&action_type).unwrap()
        };

        // Sort by newest first
        let options = mongodb::options::FindOptions::builder()
            .sort(doc! { "createdAt": -1 })
            .build();

        let cursor = self.collection
            .find(filter, options)
            .map_err(|e| ProfileError::DatabaseError(e.to_string()))?;

        let actions: Vec<UserAction> = cursor
            .filter_map(|res| res.ok())
            .collect();

        Ok(actions.into_iter().map(|a| a.target_id).collect())
    }

    fn has_acted(&self, user_id: &DbId, target_id: &DbId, action_type: UserActionType) -> ProfileResult<bool> {
        let user_bson_oid = oid::ObjectId::from_bytes(user_id.as_bytes().clone());
        let target_bson_oid = oid::ObjectId::from_bytes(target_id.as_bytes().clone());
        
        let filter = doc! {
            "userId": user_bson_oid,
            "targetId": target_bson_oid,
            "actionType": mongodb::bson::to_bson(&action_type).unwrap()
        };

        let count = self.collection
            .count_documents(filter, None)
            .map_err(|e| ProfileError::DatabaseError(e.to_string()))?;

        Ok(count > 0)
    }

    fn clear_actions(&self, user_id: &DbId, action_type: UserActionType) -> ProfileResult<()> {
        let user_bson_oid = oid::ObjectId::from_bytes(user_id.as_bytes().clone());
        let filter = doc! {
            "userId": user_bson_oid,
            "actionType": mongodb::bson::to_bson(&action_type).unwrap()
        };

        self.collection
            .delete_many(filter, None)
            .map_err(|e| ProfileError::DatabaseError(e.to_string()))?;

        Ok(())
    }
}
