//! 图书章节表 HTTP 控制器。
//!
//! 两个入口的区别只在“要不要正文”：
//! * 目录页：只返回章节标题、上一章/下一章等元数据；
//! * 阅读页：额外返回章节正文。

use axum::{
    Json,
    extract::{Path, State},
};
use sea_orm::DatabaseConnection;

use crate::{error::ApiError, models::BookChapter, services::chapters};

/// 返回指定图书的章节目录；目录接口不读取正文。
pub async fn for_book(
    State(db): State<DatabaseConnection>,
    Path(book_id): Path<i32>,
) -> Result<Json<Vec<BookChapter>>, ApiError> {
    Ok(Json(chapters::find(&db, Some(book_id), None, false).await?))
}

/// 返回指定章节的详情；详情接口读取章节正文。
pub async fn detail(
    State(db): State<DatabaseConnection>,
    Path(id): Path<i32>,
) -> Result<Json<BookChapter>, ApiError> {
    chapters::find(&db, None, Some(id), true)
        .await?
        .into_iter()
        .next()
        .map(Json)
        .ok_or(ApiError::NotFound("chapter not found or unpublished"))
}
