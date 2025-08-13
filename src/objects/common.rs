use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct Pagination {
    pub page: u64,
    pub page_size: u64,
}
#[derive(Debug, Serialize)]
pub struct PageResult<T> {
    pub result: Vec<T>,
    pub total: u64,
}
