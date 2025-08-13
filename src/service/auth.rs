use crate::common::{AppError, generate_jwt};
use crate::entities::admins;
use crate::objects::auth::LoginInput;
use bcrypt::verify;
use sea_orm::ColumnTrait;
use sea_orm::QueryFilter;
use sea_orm::{DatabaseConnection, EntityTrait};

pub async fn handle_login(db: &DatabaseConnection, input: &LoginInput) -> Result<String, AppError> {
    // 1. 根据用户名查询管理员
    let admin = admins::Entity::find()
        .filter(admins::Column::Username.eq(input.username.clone()))
        .filter(admins::Column::IsActive.eq(true))
        .one(db)
        .await
        .map_err(|e| AppError::program_with("查询用户失败", e))?;

    // 2. 如果没找到管理员
    let admin = match admin {
        Some(a) => a,
        None => return Err(AppError::business_wrong("找不到用户")),
    };

    // 3. 验证密码
    let valid = verify(&input.password, &admin.password_hash)
        .map_err(|_| AppError::business_wrong("密码验证失败"))?;

    if !valid {
        return Err(AppError::business_wrong("用户名或密码错误"));
    }

    // 4. 生成 JWT Token
    let token = generate_jwt(admin.id).map_err(|e| AppError::program_with("生成Token失败", e))?;

    // 5. 返回 token
    Ok(token)
}
