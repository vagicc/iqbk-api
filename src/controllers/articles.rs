//! 文章表 HTTP 控制器。

use axum::{Json, extract::{Path, State}};
use sea_orm::DatabaseConnection;

use crate::{error::ApiError, models::Article, services::articles};

/// 返回文章列表；列表接口不读取正文。
pub async fn list(State(db): State<DatabaseConnection>) -> Result<Json<Vec<Article>>, ApiError> {
    Ok(Json(articles::find(&db, None, false).await?))
}

/// 根据文章 ID 返回详情。
pub async fn detail(
    State(db): State<DatabaseConnection>,
    Path(id): Path<i32>,
) -> Result<Json<Article>, ApiError> {
    articles::find(&db, Some(id), true)
        .await?
        .into_iter()
        .next()
        .map(Json)
        .ok_or(ApiError::NotFound("article not found"))
}
