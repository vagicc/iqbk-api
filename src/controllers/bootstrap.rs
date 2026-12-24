//! 启动聚合数据 HTTP 控制器。

use axum::{Json, extract::State};
use sea_orm::DatabaseConnection;

use crate::{error::ApiError, models::Bootstrap, services::bootstrap};

/// 返回前端首次加载所需的聚合数据。
pub async fn get(State(db): State<DatabaseConnection>) -> Result<Json<Bootstrap>, ApiError> {
    Ok(Json(bootstrap::find(&db).await?))
}
