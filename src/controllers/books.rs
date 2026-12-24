//! 图书表 HTTP 控制器。

use axum::{Json, extract::State};
use sea_orm::DatabaseConnection;

use crate::{error::ApiError, models::Book, services::books};

/// 返回全部图书。
pub async fn list(State(db): State<DatabaseConnection>) -> Result<Json<Vec<Book>>, ApiError> {
    Ok(Json(books::find(&db, None).await?))
}

/// 根据路径中的图书 ID 返回单本图书。
pub async fn detail(
    State(db): State<DatabaseConnection>,
    axum::extract::Path(id): axum::extract::Path<i32>,
) -> Result<Json<Book>, ApiError> {
    books::find(&db, Some(id))
        .await?
        .into_iter()
        .next()
        .map(Json)
        .ok_or(ApiError::NotFound("book not found"))
}
