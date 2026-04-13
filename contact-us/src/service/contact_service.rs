use std::sync::Arc;
use crate::models::{ContactRequest, CreateContactRequest};
use crate::store::ContactStore;
use crate::utils::errors::ContactResult;

pub struct ContactService {
    store: Arc<dyn ContactStore>,
}

impl ContactService {
    pub fn new(store: Arc<dyn ContactStore>) -> Self {
        Self { store }
    }

    pub fn create_contact(
        &self, 
        input: CreateContactRequest
    ) -> ContactResult<ContactRequest> {
        let contact = ContactRequest {
            id:          None,
            username:    input.username,
            email:       input.email,
            message:     input.message,
            source:      input.source.to_lowercase(),
            created_at:  chrono::Utc::now(),
        };

        self.store.create(contact)
    }

    pub fn list_contacts(
        &self, 
        page: u32, 
        limit: u32
    ) -> ContactResult<(Vec<ContactRequest>, u64)> {
        self.store.list(page, limit)
    }
}
