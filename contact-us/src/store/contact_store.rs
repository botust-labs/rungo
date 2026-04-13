use crate::models::ContactRequest;
use crate::utils::errors::ContactResult;

pub trait ContactStore: Send + Sync {
    fn create(&self, contact: ContactRequest
    ) -> ContactResult<ContactRequest>;
        
    fn list(&self, page: u32, limit: u32
    ) -> ContactResult<(Vec<ContactRequest>, u64)>;
}
