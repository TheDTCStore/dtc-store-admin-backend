use crate::common::{ApiResponse, AppError};
use crate::objects::admin::{
    AdminItem, CreateAdminItemInput, DeleteAdminItemInput, ModifyAdminItemInput,
};
use crate::objects::common::{PageResult, Pagination};
use crate::service::admin::{
    create_admin_item, delete_admin_item, query_admin_list, update_admin_item,
};
use axum::extract::Query;
use axum::routing::{get, post};
use axum::{Extension, Json, Router};
use sea_orm::DatabaseConnection;

pub fn routes() -> Router {
    Router::new()
        .route("/list", get(admin_list_query))
        .route("/add", post(admin_item_create))
        .route("/modify", post(admin_item_update))
        .route("/delete", post(admin_item_delete))
}
async fn admin_list_query(
    Extension(db): Extension<DatabaseConnection>,
    Query(input): Query<Pagination>,
) -> Result<Json<ApiResponse<PageResult<AdminItem>>>, AppError> {
    let page = input.page.max(1);
    let page_size = input.page_size.min(100).max(1);
    let list = query_admin_list(&db, page, page_size).await?;
    Ok(Json(ApiResponse::ok(list)))
}
async fn admin_item_update(
    Extension(db): Extension<DatabaseConnection>,
    Json(input): Json<ModifyAdminItemInput>,
) -> Result<Json<ApiResponse<bool>>, AppError> {
    let result = update_admin_item(&db, &input).await?;
    Ok(Json(ApiResponse::ok(result)))
}
async fn admin_item_create(
    Extension(db): Extension<DatabaseConnection>,
    Json(input): Json<CreateAdminItemInput>,
) -> Result<Json<ApiResponse<bool>>, AppError> {
    let result = create_admin_item(&db, &input).await?;
    Ok(Json(ApiResponse::ok(result)))
}
async fn admin_item_delete(
    Extension(db): Extension<DatabaseConnection>,
    Json(input): Json<DeleteAdminItemInput>,
) -> Result<Json<ApiResponse<bool>>, AppError> {
    let result = delete_admin_item(&db, &input.id).await?;
    Ok(Json(ApiResponse::ok(result)))
}
