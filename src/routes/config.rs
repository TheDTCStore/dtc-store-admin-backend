use crate::common::{ApiResponse, AppError};
use crate::objects::config::HomepageConfig;
use crate::service::config::{query_config, update_config};
use axum::routing::{get, post};
use axum::{Extension, Json, Router};
use sea_orm::DatabaseConnection;

pub fn routes() -> Router {
    Router::new()
        .route("/get", get(config_show))
        .route("/modify", post(config_modify))
}

async fn config_show(
    Extension(db): Extension<DatabaseConnection>,
) -> Result<Json<ApiResponse<HomepageConfig>>, AppError> {
    let config = query_config(&db).await?;
    Ok(Json(ApiResponse::ok(config)))
}

async fn config_modify(
    Extension(db): Extension<DatabaseConnection>,
    Json(payload): Json<HomepageConfig>,
) -> Result<Json<ApiResponse<bool>>, AppError> {
    let result = update_config(&db, payload.id, payload.config).await?;
    Ok(Json(ApiResponse::ok(result)))
}
