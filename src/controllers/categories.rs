//! 图书分类和文章分类 HTTP 控制器。
//!
//! 它们共用同一个服务函数，用 `bool` 区分查哪张表。
//! 这样新增“分类”相关接口时，不必复制两份逻辑。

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
