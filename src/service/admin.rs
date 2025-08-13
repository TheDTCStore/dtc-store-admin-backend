use crate::common::AppError;
use crate::entities::admins;
use crate::entities::admins::{ActiveModel, Column};
use crate::entities::prelude::Admins;
use crate::objects::admin::{AdminItem, CreateAdminItemInput, ModifyAdminItemInput};
use crate::objects::common::PageResult;
use bcrypt::{DEFAULT_COST, hash};
use chrono::Utc;
use sea_orm::ColumnTrait;
use sea_orm::QueryFilter;
use sea_orm::{
    ActiveModelTrait, DatabaseConnection, EntityTrait, IntoActiveModel, PaginatorTrait,
    QuerySelect, Set,
};

pub async fn query_admin_list(
    db: &DatabaseConnection,
    page: u64,
    page_size: u64,
) -> Result<PageResult<AdminItem>, AppError> {
    let paginator = admins::Entity::find()
        .select_only()
        .column(Column::Id)
        .column(Column::Username)
        .column(Column::Role)
        .column(Column::IsActive)
        .column(Column::CreatedAt)
        .column(Column::UpdatedAt)
        .into_model::<AdminItem>()
        .paginate(db, page_size);
    let result = paginator
        .fetch_page(page.saturating_sub(1))
        .await
        .map_err(|e| AppError::program_with("获取分页结果失败", e))?;
    let total = paginator
        .num_items()
        .await
        .map_err(|e| AppError::program_with("获取分页总数失败", e))?;
    Ok(PageResult { result, total })
}
pub async fn update_admin_item(
    db: &DatabaseConnection,
    input: &ModifyAdminItemInput,
) -> Result<bool, AppError> {
    let admin = admins::Entity::find_by_id(input.id)
        .one(db)
        .await
        .map_err(|e| AppError::program_with("查询该管理员失败", e))?;
    let mut admin = match admin {
        Some(admin) => admin.into_active_model(),
        None => return Err(AppError::business_wrong("找不到该管理员数据")),
    };
    if let Some(username) = &input.username {
        admin.username = Set(username.clone());
    }
    if let Some(role) = &input.role {
        admin.role = Set(Option::from(role.clone()));
    }
    if let Some(is_active) = input.is_active {
        admin.is_active = Set(is_active);
    }
    admin.updated_at = Set(Some(Utc::now().naive_utc()));
    let updated = admin
        .update(db)
        .await
        .map_err(|e| AppError::program_with("更新该管理员失败", e))?;
    Ok(updated.id == input.id)
}
pub async fn delete_admin_item(db: &DatabaseConnection, admin_id: &i32) -> Result<bool, AppError> {
    // 执行删除操作
    let result = admins::Entity::delete_by_id(*admin_id)
        .exec(db)
        .await
        .map_err(|e| AppError::program_with("删除该管理员失败", e))?;
    // result.rows_affected 返回受影响的行数，>0 表示删除成功
    Ok(result.rows_affected > 0)
}
pub async fn create_admin_item(
    db: &DatabaseConnection,
    input: &CreateAdminItemInput,
) -> Result<bool, AppError> {
    // 1. 检查用户名是否已存在
    let exists = Admins::find()
        .filter(Column::Username.eq(&input.username))
        .one(db)
        .await
        .map_err(|e| AppError::program_with("查询用户名失败", e))?;
    if exists.is_some() {
        return Err(AppError::business_wrong("用户名已存在"));
    }
    // ２. 加密密码
    let password_hash = hash(&input.password, DEFAULT_COST)
        .map_err(|e| AppError::program_with("密码加密失败", e))?;
    // ３. 构造 ActiveModel
    let admin = ActiveModel {
        username: Set(input.username.clone()),
        password_hash: Set(password_hash),
        role: Set(Option::from(
            input
                .role
                .clone()
                .unwrap_or_else(|| "superadmin".to_string()),
        )),
        ..Default::default()
    };
    // 4. 插入数据库
    admin
        .insert(db)
        .await
        .map_err(|e| AppError::program_with("创建管理员失败", e))?;
    Ok(true)
}
