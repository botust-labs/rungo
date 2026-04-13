//! MongoDB Profile Store Implementation

use mongodb::bson::{doc, oid};
use mongodb::sync::Collection;
use chrono::Utc;

use crate::models::profile::{Profile, UpdateProfileInput, VerificationStatus, UserPreferences};
use crate::store::profile_store::{ProfileResult, ProfileStore, ProfileError};
use database::utils::DbId;

pub struct MongoProfileStore {
    collection: Collection<Profile>,
}

impl MongoProfileStore {
    pub fn new(collection: Collection<Profile>) -> Self {
        Self { collection }
    }
}

impl ProfileStore for MongoProfileStore {
    fn create(&self, user_id: &DbId) -> ProfileResult<Profile> {
        let profile = Profile {
            user_id: user_id.clone(),
            bio: None,
            avatar_url: None,
            display_name: None,
            verification: VerificationStatus::default(),
            location: None,
            city: None,
            country: "KE".to_string(), // Default to Kenya for Rungo
            timezone: "Africa/Nairobi".to_string(),
            billing: None,
            member_since: Utc::now(),
            preferences: UserPreferences::default(),
            created_at: Utc::now(),
            updated_at: None,
        };

        self.collection
            .insert_one(&profile, None)
            .map_err(|e| ProfileError::DatabaseError(e.to_string()))?;

        Ok(profile)
    }

    fn find_by_user_id(&self, user_id: &DbId) -> ProfileResult<Option<Profile>> {
        let bson_oid = oid::ObjectId::from_bytes(user_id.as_bytes().clone());
        let filter = doc! { "userId": { "$in": [user_id.to_string(), bson_oid] } };

        let result = self.collection
            .find_one(filter, None)
            .map_err(|e| ProfileError::DatabaseError(e.to_string()))?;

        Ok(result)
    }

    fn update(&self, user_id: &DbId, input: UpdateProfileInput) -> ProfileResult<Profile> {
        let mut update_doc = doc! { "$set": { "updatedAt": Utc::now() } };
        let set = update_doc.get_document_mut("$set").unwrap();

        if let Some(bio) = input.bio { set.insert("bio", bio); }
        if let Some(avatar) = input.avatar_url { set.insert("avatarUrl", avatar); }
        if let Some(name) = input.display_name { set.insert("displayName", name); }
        if let Some(loc) = input.location { set.insert("location", loc); }
        if let Some(city) = input.city { set.insert("city", city); }
        if let Some(pref) = input.preferences {
            let pref_bson = mongodb::bson::to_bson(&pref).unwrap();
            set.insert("preferences", pref_bson);
        }
        if let Some(billing) = input.billing {
            let billing_bson = mongodb::bson::to_bson(&billing).unwrap();
            set.insert("billing", billing_bson);
        }

        let bson_oid = oid::ObjectId::from_bytes(user_id.as_bytes().clone());
        let filter = doc! { "userId": { "$in": [user_id.to_string(), bson_oid] } };

        self.collection
            .update_one(filter.clone(), update_doc, None)
            .map_err(|e| ProfileError::DatabaseError(e.to_string()))?;

        self.find_by_user_id(user_id)?
            .ok_or(ProfileError::NotFound)
    }

    fn delete(&self, user_id: &DbId) -> ProfileResult<()> {
        let bson_oid = oid::ObjectId::from_bytes(user_id.as_bytes().clone());
        let filter = doc! { "userId": { "$in": [user_id.to_string(), bson_oid] } };

        self.collection
            .delete_one(filter, None)
            .map_err(|e| ProfileError::DatabaseError(e.to_string()))?;

        Ok(())
    }
}
