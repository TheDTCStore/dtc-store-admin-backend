use crate::common::AppError;
use crate::entities::homepage;
use crate::entities::homepage::Column;
use crate::entities::prelude::Homepage;
use crate::objects::config::HomepageConfig;
use sea_orm::ColumnTrait;
use sea_orm::EntityTrait;
use sea_orm::QueryFilter;
use sea_orm::prelude::Json;
use sea_orm::{ActiveModelTrait, DatabaseConnection};
use sea_orm::{QuerySelect, Set};

pub async fn query_config(db: &DatabaseConnection) -> Result<HomepageConfig, AppError> {
    let homepage_data = Homepage::find()
        .select_only()
        .column(Column::Id)
        .column(Column::Config)
        .filter(Column::IsActive.eq(true))
        .into_model::<HomepageConfig>()
        .one(db)
        .await
        .map_err(|e| AppError::program_with("查询首页配置失败", e))?
        .ok_or_else(|| AppError::business_wrong("未找到首页配置数据"))?;

    Ok(homepage_data)
}

pub async fn update_config(
    db: &DatabaseConnection,
    id: i32,
    config: Json,
) -> Result<bool, AppError> {
    let existing = homepage::Entity::find_by_id(id)
        .one(db)
        .await
        .map_err(|e| AppError::program_with("查询首页配置失败", e))?
        .ok_or_else(|| AppError::business_wrong("未找到对应配置项"))?;

    let mut model: homepage::ActiveModel = existing.into();
    model.config = Set(config);

    model
        .update(db)
        .await
        .map_err(|e| AppError::program_with("更新配置失败", e))?;

    Ok(true)
}
