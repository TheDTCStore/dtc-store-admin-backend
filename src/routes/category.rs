use crate::common::{ApiResponse, AppError};
use crate::objects::category::{
    CategoryItem, CreateCategoryInput, DeleteCategoryInput, ModifyCategoryInput,
};
use crate::objects::common::{PageResult, Pagination};
use crate::service::category::{
    create_category_item, delete_category_item, query_category_list, update_category_item,
};
use axum::{
    Extension, Json, Router,
    extract::Query,
    routing::{get, post},
};
use sea_orm::DatabaseConnection;

pub fn routes() -> Router {
    Router::new()
        .route("/list", get(category_list_query))
        .route("/add", post(category_item_create))
        .route("/modify", post(category_item_update))
        .route("/delete", post(category_item_delete))
}

async fn category_list_query(
    Extension(db): Extension<DatabaseConnection>,
    Query(input): Query<Pagination>,
) -> Result<Json<ApiResponse<PageResult<CategoryItem>>>, AppError> {
    let page = input.page.max(1);
    let page_size = input.page_size.min(100).max(1);
    let list = query_category_list(&db, page, page_size).await?;
    Ok(Json(ApiResponse::ok(list)))
}

async fn category_item_create(
    Extension(db): Extension<DatabaseConnection>,
    Json(input): Json<CreateCategoryInput>,
) -> Result<Json<ApiResponse<bool>>, AppError> {
    let result = create_category_item(&db, &input).await?;
    Ok(Json(ApiResponse::ok(result)))
}

async fn category_item_update(
    Extension(db): Extension<DatabaseConnection>,
    Json(input): Json<ModifyCategoryInput>,
) -> Result<Json<ApiResponse<bool>>, AppError> {
    let result = update_category_item(&db, &input).await?;
    Ok(Json(ApiResponse::ok(result)))
}

async fn category_item_delete(
    Extension(db): Extension<DatabaseConnection>,
    Json(input): Json<DeleteCategoryInput>,
) -> Result<Json<ApiResponse<bool>>, AppError> {
    let result = delete_category_item(&db, &input.id).await?;
    Ok(Json(ApiResponse::ok(result)))
}
