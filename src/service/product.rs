use crate::common::AppError;
use crate::entities::products::Column;
use crate::entities::{
    categories, product_attribute_values, product_attributes, product_metadata, products,
};
use crate::objects::common::PageResult;
use crate::objects::product::{
    Category, CreateProductItemInput, ModifyProductItemInput, ProductAttributeAddInput,
    ProductAttributeOutput, ProductAttributeValueAddInput, ProductItem, ProductMetadataAddInput,
    ProductMetadataOutput,
};
use chrono::Utc;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, Condition, DatabaseConnection, EntityTrait, IntoActiveModel,
    PaginatorTrait, QueryFilter, QueryOrder, QuerySelect, Set,
};

pub async fn query_product_list(
    db: &DatabaseConnection,
    page: u64,
    page_size: u64,
    keyword: Option<String>,
    category_id: i64,
) -> Result<PageResult<ProductItem>, AppError> {
    // 构建初始查询条件
    let mut condition = Condition::all();
    // 如果 keyword 存在，添加 LIKE 查询条件
    if let Some(ref kw) = keyword {
        let pattern = format!("%{}%", kw);
        condition = condition.add(Column::Name.like(pattern));
    }
    // 如果 category_id > 0，添加 category_id 过滤
    if category_id > 0 {
        condition = condition.add(Column::CategoryId.eq(category_id));
    }
    let query = products::Entity::find()
        .select_only()
        .column(Column::Id)
        .column(Column::Name)
        .column(Column::Description)
        .column(Column::CategoryId)
        .column(Column::IsActive)
        .column(Column::CreatedAt)
        .column(Column::UpdatedAt)
        .filter(condition)
        .into_model::<ProductItem>();

    let paginator = query.paginate(db, page_size);

    let result = paginator
        .fetch_page(page.saturating_sub(1))
        .await
        .map_err(|e| AppError::program_with("获取分页失败", e))?;

    let total = paginator
        .num_items()
        .await
        .map_err(|e| AppError::program_with("获取总数失败", e))?;

    Ok(PageResult { result, total })
}
pub async fn create_product_item(
    db: &DatabaseConnection,
    input: &CreateProductItemInput,
) -> Result<bool, AppError> {
    let model = products::ActiveModel {
        name: Set(input.name.clone()),
        base_price: Set(input.base_price.clone()),
        description: Set(input.description.clone()),
        category_id: Set(input.category_id),
        is_active: Set(input.is_active.unwrap_or(false)),
        ..Default::default()
    };

    model
        .insert(db)
        .await
        .map_err(|e| AppError::program_with("创建商品失败", e))?;

    Ok(true)
}
pub async fn update_product_item(
    db: &DatabaseConnection,
    input: &ModifyProductItemInput,
) -> Result<bool, AppError> {
    let item = products::Entity::find_by_id(input.id)
        .one(db)
        .await
        .map_err(|e| AppError::program_with("查询商品失败", e))?;

    let mut item = match item {
        Some(i) => i.into_active_model(),
        None => return Err(AppError::business_wrong("找不到该商品")),
    };

    if let Some(name) = &input.name {
        item.name = Set(name.clone());
    }
    if let Some(description) = &input.description {
        item.description = Set(Option::from(description.clone()));
    }
    if let Some(category_id) = input.category_id {
        item.category_id = Set(Some(category_id));
    }
    if let Some(is_active) = input.is_active {
        item.is_active = Set(is_active);
    }
    item.updated_at = Set(Some(Utc::now().naive_utc()));

    let updated = item
        .update(db)
        .await
        .map_err(|e| AppError::program_with("更新商品失败", e))?;

    Ok(updated.id == input.id)
}
pub async fn query_category(db: &DatabaseConnection) -> Result<Vec<Category>, AppError> {
    let categories = categories::Entity::find()
        .select_only()
        .column(categories::Column::Id)
        .column(categories::Column::Name)
        .filter(categories::Column::IsActive.eq(true))
        .into_model::<Category>()
        .all(db)
        .await
        .map_err(|e| AppError::program_with("查询商品分类失败", e))?;
    Ok(categories)
}

pub async fn query_product_item_metadata(
    db: &DatabaseConnection,
    product_id: i32,
) -> Result<ProductMetadataOutput, AppError> {
    let metadata = product_metadata::Entity::find()
        .select_only()
        .column(product_metadata::Column::Id)
        .column(product_metadata::Column::ProductId)
        .column(product_metadata::Column::Specs)
        .column(product_metadata::Column::Images)
        .column(product_metadata::Column::Description)
        .column(product_metadata::Column::MemberBenefits)
        .column(product_metadata::Column::CreatedAt)
        .column(product_metadata::Column::UpdatedAt)
        .filter(product_metadata::Column::ProductId.eq(product_id))
        .into_model::<ProductMetadataOutput>()
        .one(db)
        .await
        .map_err(|e| AppError::program_with("查询商品元数据失败", e))?
        .ok_or_else(|| AppError::business_wrong("商品元数据不存在"))?;
    Ok(metadata)
}

pub async fn create_product_item_metadata(
    db: &DatabaseConnection,
    input: &ProductMetadataAddInput,
) -> Result<bool, AppError> {
    // 1. 检查唯一性
    let exists = product_metadata::Entity::find()
        .filter(product_metadata::Column::ProductId.eq(input.product_id))
        .one(db)
        .await
        .map_err(|e| AppError::program_with("检查商品元数据失败", e))?;

    if exists.is_some() {
        return Err(AppError::business_wrong("该商品的元数据已存在"));
    }

    // 2. 插入数据
    let active_model = product_metadata::ActiveModel {
        product_id: Set(input.product_id),
        specs: Set(input.specs.clone()),
        images: Set(input.images.clone()),
        description: Set(input.description.clone()),
        member_benefits: Set(input.member_benefits.clone()),
        ..Default::default()
    };

    active_model
        .insert(db)
        .await
        .map_err(|e| AppError::program_with("新增商品元数据失败", e))?;

    Ok(true)
}

pub async fn query_product_item_attribute(
    db: &DatabaseConnection,
    product_id: i32,
) -> Result<Vec<ProductAttributeOutput>, AppError> {
    let attributes = product_attributes::Entity::find()
        .select_only()
        .column(product_attributes::Column::Id)
        .column(product_attributes::Column::Name)
        .column(product_attributes::Column::DisplayOrder)
        .column(product_attributes::Column::CreatedAt)
        .column(product_attributes::Column::UpdatedAt)
        .filter(product_attributes::Column::ProductId.eq(product_id))
        .order_by_asc(product_attributes::Column::DisplayOrder)
        .into_model::<ProductAttributeOutput>()
        .all(db)
        .await
        .map_err(|e| AppError::program_with("查询商品属性失败", e))?;
    Ok(attributes)
}

pub async fn query_product_item_attribute_value(
    db: &DatabaseConnection,
    attribute_id: Option<i32>,
) -> Result<Vec<ProductAttributeOutput>, AppError> {
    let mut query = product_attribute_values::Entity::find()
        .select_only()
        .column(product_attribute_values::Column::Id)
        .column(product_attribute_values::Column::Value)
        .column(product_attribute_values::Column::DisplayOrder)
        .column(product_attribute_values::Column::CreatedAt)
        .column(product_attribute_values::Column::UpdatedAt);
    if let Some(attr_id) = attribute_id {
        query = query.filter(product_attribute_values::Column::AttributeId.eq(attr_id));
    }
    let values = query
        .order_by_asc(product_attribute_values::Column::DisplayOrder)
        .into_model::<ProductAttributeOutput>()
        .all(db)
        .await
        .map_err(|e| AppError::program_with("查询属性值失败", e))?;
    Ok(values)
}

pub async fn product_attribute_key_create(
    db: &DatabaseConnection,
    input: ProductAttributeAddInput,
) -> Result<bool, AppError> {
    let new_attr = product_attributes::ActiveModel {
        product_id: Set(input.product_id),
        name: Set(input.name),
        display_order: Set(input.display_order.unwrap_or(99)),
        ..Default::default()
    };

    let result = new_attr
        .insert(db)
        .await
        .map_err(|e| AppError::program_with("插入商品属性失败", e))?;

    Ok(result.id > 0)
}

pub async fn product_attribute_value_create(
    db: &DatabaseConnection,
    input: ProductAttributeValueAddInput,
) -> Result<bool, AppError> {
    let new_value = product_attribute_values::ActiveModel {
        attribute_id: Set(input.attribute_id),
        value: Set(input.value),
        display_order: Set(input.display_order.unwrap_or(0)),
        ..Default::default()
    };
    // 插入数据
    let result = new_value
        .insert(db)
        .await
        .map_err(|e| AppError::program_with("插入商品属性值失败", e))?;

    Ok(result.id > 0)
}
