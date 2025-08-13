use chrono::Utc;
use crate::common::AppError;
use crate::entities::categories;
use crate::entities::categories::{ActiveModel, Column};
use crate::objects::category::{CategoryItem, CreateCategoryInput, ModifyCategoryInput};
use crate::objects::common::PageResult;
use sea_orm::QueryFilter;
use sea_orm::{
    ActiveModelTrait, DatabaseConnection, DbConn, EntityTrait, PaginatorTrait, QuerySelect, Set,
};
use sea_orm::{ColumnTrait, IntoActiveModel};

pub async fn query_category_list(
    db: &DatabaseConnection,
    page: u64,
    page_size: u64,
) -> Result<PageResult<CategoryItem>, AppError> {
    let paginator = categories::Entity::find()
        .select_only()
        .column(Column::Id)
        .column(Column::Name)
        .column(Column::IsActive)
        .column(Column::CreatedAt)
        .column(Column::UpdatedAt)
        .into_model::<CategoryItem>()
        .paginate(db, page_size);
    let result = paginator
        .fetch_page(page.saturating_sub(1))
        .await
        .map_err(|e| AppError::program_with("获取分页分类失败", e))?;
    let total = paginator
        .num_items()
        .await
        .map_err(|e| AppError::program_with("获取分类总数失败", e))?;
    Ok(PageResult { result, total })
}

pub async fn create_category_item(
    db: &DatabaseConnection,
    input: &CreateCategoryInput,
) -> Result<bool, AppError> {
    // 1. 检查分类名是否重复
    let exists = categories::Entity::find()
        .filter(Column::Name.eq(&input.name))
        .one(db)
        .await
        .map_err(|e| AppError::program_with("检查分类名失败", e))?;
    if exists.is_some() {
        return Err(AppError::business_wrong("分类名已存在"));
    }
    // 2. 构造 ActiveModel
    let new = ActiveModel {
        name: Set(input.name.clone()),
        is_active: Set(input.is_active.unwrap_or(true).into()),
        ..Default::default()
    };
    // 3. 插入数据库
    new.insert(db)
        .await
        .map_err(|e| AppError::program_with("创建分类失败", e))?;
    Ok(true)
}

pub async fn update_category_item(
    db: &DbConn,
    input: &ModifyCategoryInput,
) -> Result<bool, AppError> {
    let item = categories::Entity::find_by_id(input.id)
        .one(db)
        .await
        .map_err(|e| AppError::program_with("查询分类失败", e))?;

    let mut item = match item {
        Some(item) => item.into_active_model(),
        None => return Err(AppError::business_wrong("找不到该分类数据")),
    };

    if let Some(name) = &input.name {
        item.name = Set(name.clone());
    }

    if let Some(is_active) = input.is_active {
        item.is_active = Set(is_active);
    }
    item.updated_at = Set(Some(Utc::now().naive_utc()));
    let updated = item
        .update(db)
        .await
        .map_err(|e| AppError::program_with("更新分类失败", e))?;

    Ok(updated.id == input.id)
}

pub async fn delete_category_item(db: &DbConn, id: &i32) -> Result<bool, AppError> {
    categories::Entity::delete_by_id(*id)
        .exec(db)
        .await
        .map_err(|e| AppError::program_with("删除分类失败", e))?;
    Ok(true)
}
