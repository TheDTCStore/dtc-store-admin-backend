use chrono::NaiveDateTime;
use sea_orm::FromQueryResult;
use sea_orm::prelude::{DateTime, Decimal, Json};
use serde::{Deserialize, Serialize};
use tracing::span::Attributes;

#[derive(Debug, Deserialize)]
pub struct ProductListInput {
    pub keyword: Option<String>,
    pub category_id: i64,
    pub page: u64,
    pub page_size: u64,
}
#[derive(Debug, Serialize, FromQueryResult)]
pub struct ProductItem {
    pub id: i32,
    pub name: String,
    pub description: Option<String>,
    pub category_id: i32,
    pub is_active: bool,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
}
#[derive(Debug, Deserialize)]
pub struct CreateProductItemInput {
    pub name: String,
    pub base_price: Decimal,
    pub description: Option<String>,
    pub category_id: Option<i32>,
    pub is_active: Option<bool>,
}
#[derive(Debug, Deserialize)]
pub struct ModifyProductItemInput {
    pub id: i32,
    pub name: Option<String>,
    pub description: Option<String>,
    pub category_id: Option<i32>,
    pub is_active: Option<bool>,
}
#[derive(FromQueryResult, Serialize, Debug)]
pub struct Category {
    pub id: i32,
    pub name: String,
}
#[derive(Deserialize, Debug)]
pub struct ProductDetailInput {
    pub product_id: i32,
}

#[derive(Deserialize, Debug)]
pub struct ProductAttributeInput {
    pub attribute_id: Option<i32>,
}

#[derive(Deserialize, Debug)]
pub struct ProductAttributeAddInput {
    pub product_id: i32,
    pub name: String,
    pub display_order: Option<i32>,
}

#[derive(Deserialize, Debug)]
pub struct ProductAttributeValueAddInput {
    pub attribute_id: i32,
    pub value: String,
    pub display_order: Option<i32>,
}

#[derive(Serialize, FromQueryResult, Debug)]
pub struct ProductMetadataOutput {
    pub id: i32,
    pub product_id: i32,
    pub specs: Option<Json>,
    pub images: Option<Json>,
    pub description: Option<String>,
    pub member_benefits: Option<Json>,
    pub created_at: Option<DateTime>,
    pub updated_at: Option<DateTime>,
}

#[derive(Deserialize, Debug)]
pub struct ProductMetadataAddInput {
    pub product_id: i32,
    pub specs: Option<Json>,
    pub images: Option<Json>,
    pub description: Option<String>,
    pub member_benefits: Option<Json>,
}
#[derive(FromQueryResult, Serialize, Debug)]
pub struct ProductAttributeOutput {
    pub id: i32,
    pub name: String,
    pub display_order: i32,
    pub created_at: Option<DateTime>,
    pub updated_at: Option<DateTime>,
}
