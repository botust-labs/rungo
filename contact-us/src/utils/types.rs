use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaginationParams {
    pub page:  Option<u32>,
    pub limit: Option<u32>,
}
