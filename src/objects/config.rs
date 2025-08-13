use sea_orm::FromQueryResult;
use sea_orm::prelude::Json;
use serde::{Deserialize, Serialize};

#[derive(Debug, FromQueryResult, Deserialize, Serialize)]
pub struct HomepageConfig {
    pub id: i32,
    pub config: Json,
}
