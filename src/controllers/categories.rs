//! 图书分类和文章分类 HTTP 控制器。

use axum::{Json, extract::State};
use sea_orm::DatabaseConnection;

use crate::{error::ApiError, services::categories};

/// 返回已启用的图书分类名称。
pub async fn books(State(db): State<DatabaseConnection>) -> Result<Json<Vec<String>>, ApiError> {
    Ok(Json(categories::find(&db, true).await?))
}

/// 返回已启用的文章分类名称。
pub async fn articles(State(db): State<DatabaseConnection>) -> Result<Json<Vec<String>>, ApiError> {
    Ok(Json(categories::find(&db, false).await?))
}
