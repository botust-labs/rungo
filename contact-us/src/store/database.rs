use mongodb::sync::Collection;
use crate::models::ContactRequest;
use crate::store::ContactStore;
use crate::utils::errors::{ContactError, ContactResult};
use database::utils::ObjectId;

pub struct MongoContactStore {
    collection: Collection<ContactRequest>,
}

impl MongoContactStore {
    pub fn new(collection: Collection<ContactRequest>) -> Self {
        Self { collection }
    }
}

impl ContactStore for MongoContactStore {
    fn create(&self, mut contact: ContactRequest
    ) -> ContactResult<ContactRequest> {
        let result = self.collection.insert_one(&contact, None)
            .map_err(|e| ContactError::internal_error(
                &format!("Failed to save contact request: {}", e)))?;
        
        if let Some(id) = result.inserted_id.as_object_id() {
            contact.id = Some(ObjectId::from_bytes(id.bytes()));
        }
        
        Ok(contact)
    }

    fn list(&self, page: u32, limit: u32
    ) -> ContactResult<(Vec<ContactRequest>, u64)> {
        let total = self.collection.count_documents(None, None)
            .map_err(|e| ContactError::internal_error(
                &format!("Failed to count contacts: {}", e)))?;

        let options = mongodb::options::FindOptions::builder()
            .skip(Some(((page - 1) * limit) as u64))
            .limit(Some(limit as i64))
            .sort(mongodb::bson::doc! { "created_at": -1 })
            .build();

        let cursor = self.collection.find(None, options)
            .map_err(|e| ContactError::internal_error(
                &format!("Failed to list contacts: {}", e)))?;

        let contacts: Result<Vec<ContactRequest>, _> = cursor.collect();
        let contacts = contacts.map_err(|e| ContactError::internal_error(
            &format!("Failed to collect contacts: {}", e)))?;

        Ok((contacts, total))
    }
}
