use crate::common::{ApiResponse, AppError};
use crate::objects::common::PageResult;
use crate::objects::product::{
    Category, CreateProductItemInput, ModifyProductItemInput, ProductAttributeAddInput,
    ProductAttributeInput, ProductAttributeOutput, ProductAttributeValueAddInput,
    ProductDetailInput, ProductItem, ProductListInput, ProductMetadataAddInput,
    ProductMetadataOutput,
};
use crate::service::product::{
    create_product_item, create_product_item_metadata, product_attribute_key_create,
    product_attribute_value_create, query_category, query_product_item_attribute,
    query_product_item_attribute_value, query_product_item_metadata, query_product_list,
    update_product_item,
};
use axum::extract::Query;
use axum::routing::{get, post};
use axum::{Extension, Json, Router};
use sea_orm::DatabaseConnection;

pub fn routes() -> Router {
    Router::new()
        .route("/categories", get(categories))
        .route("/list", post(product_list_query))
        .route("/add", post(product_item_create))
        .route("/modify", post(product_item_modify))
        .route("/metadata/get", post(product_item_metadata_get))
        .route("/metadata/add", post(product_item_metadata_add))
        .route("/attribute/key/list", get(product_attribute_key_list))
        .route("/attribute/key/add", get(product_attribute_key_add))
        .route("/attribute/value/get", get(product_attribute_value_get))
        .route("/attribute/value/add", get(product_attribute_value_add))
    // .route("/delete", post(product_item_delete))
}
async fn categories(
    Extension(db): Extension<DatabaseConnection>,
) -> Result<Json<ApiResponse<Vec<Category>>>, AppError> {
    let categories = query_category(&db).await?;
    Ok(Json(ApiResponse::ok(categories)))
}
async fn product_list_query(
    Extension(db): Extension<DatabaseConnection>,
    Json(input): Json<ProductListInput>,
) -> Result<Json<ApiResponse<PageResult<ProductItem>>>, AppError> {
    let page = input.page.max(1);
    let page_size = input.page_size.min(100).max(1);
    let list = query_product_list(&db, page, page_size, input.keyword, input.category_id).await?;
    Ok(Json(ApiResponse::ok(list)))
}
async fn product_item_create(
    Extension(db): Extension<DatabaseConnection>,
    Json(input): Json<CreateProductItemInput>,
) -> Result<Json<ApiResponse<bool>>, AppError> {
    let result = create_product_item(&db, &input).await?;
    Ok(Json(ApiResponse::ok(result)))
}
async fn product_item_modify(
    Extension(db): Extension<DatabaseConnection>,
    Json(input): Json<ModifyProductItemInput>,
) -> Result<Json<ApiResponse<bool>>, AppError> {
    let result = update_product_item(&db, &input).await?;
    Ok(Json(ApiResponse::ok(result)))
}

async fn product_item_metadata_get(
    Extension(db): Extension<DatabaseConnection>,
    Json(input): Json<ProductDetailInput>,
) -> Result<Json<ApiResponse<ProductMetadataOutput>>, AppError> {
    let metadata = query_product_item_metadata(&db, input.product_id).await?;
    Ok(Json(ApiResponse::ok(metadata)))
}

async fn product_item_metadata_add(
    Extension(db): Extension<DatabaseConnection>,
    Json(input): Json<ProductMetadataAddInput>,
) -> Result<Json<ApiResponse<bool>>, AppError> {
    let result = create_product_item_metadata(&db, &input).await?;
    Ok(Json(ApiResponse::ok(result)))
}
async fn product_attribute_key_list(
    Extension(db): Extension<DatabaseConnection>,
    Query(input): Query<ProductDetailInput>,
) -> Result<Json<ApiResponse<Vec<ProductAttributeOutput>>>, AppError> {
    let attributes = query_product_item_attribute(&db, input.product_id).await?;
    Ok(Json(ApiResponse::ok(attributes)))
}

async fn product_attribute_key_add(
    Extension(db): Extension<DatabaseConnection>,
    Json(input): Json<ProductAttributeAddInput>,
) -> Result<Json<ApiResponse<bool>>, AppError> {
    let result = product_attribute_key_create(&db, input).await?;
    Ok(Json(ApiResponse::ok(result)))
}

async fn product_attribute_value_get(
    Extension(db): Extension<DatabaseConnection>,
    Json(input): Json<ProductAttributeInput>,
) -> Result<Json<ApiResponse<Vec<ProductAttributeOutput>>>, AppError> {
    let values = query_product_item_attribute_value(&db, input.attribute_id).await?;
    Ok(Json(ApiResponse::ok(values)))
}

async fn product_attribute_value_add(
    Extension(db): Extension<DatabaseConnection>,
    Json(input): Json<ProductAttributeValueAddInput>,
) -> Result<Json<ApiResponse<bool>>, AppError> {
    let result = product_attribute_value_create(&db, input).await?;
    Ok(Json(ApiResponse::ok(result)))
}
