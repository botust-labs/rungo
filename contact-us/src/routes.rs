use std::sync::Arc;
use actix_web::web;
use crate::store::{ContactStore, MongoContactStore};
use crate::service::ContactService;

/// Application state for contact-us handlers.
pub struct ContactAppState {
    pub contact_service: Arc<ContactService>,
}

impl Clone for ContactAppState {
    fn clone(&self) -> Self {
        Self {
            contact_service: self.contact_service.clone(),
        }
    }
}

/// Initialize contact-us module with database.
pub fn init(mongo_db: &mongodb::sync::Database) -> ContactAppState {
    middleware::tracing::info!("Initializing Contact-us module...");
    let contact_store = Arc::new(MongoContactStore::new(
        mongo_db.collection("contact_requests"))) as Arc<dyn ContactStore>;
    let contact_service = Arc::new(ContactService::new(contact_store));
    
    middleware::tracing::info!("Contact-us stores and services initialized");
    ContactAppState {
        contact_service,
    }
}

/// Configure contact-us routes.
pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/contact-us")
            .route("", web::post().to(crate::handler::handle_contact_us))
            .route("", web::get().to(crate::handler::list_contacts))
    );
}
