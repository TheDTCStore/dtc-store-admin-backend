use sea_orm::FromQueryResult;
use sea_orm::prelude::DateTime;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, FromQueryResult)]
pub struct AdminItem {
    pub id: i32,
    pub username: String,
    pub role: Option<String>,
    pub is_active: Option<bool>,
    pub created_at: DateTime,
    pub updated_at: DateTime,
}
#[derive(Debug, Deserialize)]
pub struct ModifyAdminItemInput {
    pub id: i32,
    pub username: Option<String>,
    pub role: Option<String>,
    pub is_active: Option<bool>,
}
#[derive(Debug, Deserialize)]
pub struct DeleteAdminItemInput {
    pub id: i32,
}
#[derive(Debug, Deserialize)]
pub struct CreateAdminItemInput {
    pub username: String,
    pub password: String,
    pub role: Option<String>,
}

