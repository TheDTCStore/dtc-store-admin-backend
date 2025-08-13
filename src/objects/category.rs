use sea_orm::FromQueryResult;
use sea_orm::prelude::DateTime;
use serde::{Deserialize, Serialize};

#[derive(FromQueryResult, Serialize, Debug)]
pub struct CategoryItem {
    pub id: i32,
    pub name: String,
    pub is_active: bool,
    pub created_at: DateTime,
    pub updated_at: DateTime,
}

#[derive(Deserialize)]
pub struct CreateCategoryInput {
    pub name: String,
    pub is_active: Option<bool>,
}

#[derive(Deserialize)]
pub struct ModifyCategoryInput {
    pub id: i32,
    pub name: Option<String>,
    pub is_active: Option<bool>,
}

#[derive(Deserialize)]
pub struct DeleteCategoryInput {
    pub id: i32,
}
