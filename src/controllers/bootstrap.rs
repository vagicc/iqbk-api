//! 启动聚合数据 HTTP 控制器。
//!
//! 前端首次加载只需请求一次 `/api/bootstrap`，就能同时拿到
//! 首页书籍、章节目录、文章列表、最近评论和分类。

use axum::{
    Json,
    extract::{Query, State},
};
use sea_orm::DatabaseConnection;

use crate::{
    error::ApiError,
    models::{BookQuery, Bootstrap},
    services::{books, bootstrap},
};

/// 返回前端首次加载所需的聚合数据。
///
/// 书籍仍然按页返回（默认第一页），避免首页一次加载全部图书。
pub async fn get(
    State(db): State<DatabaseConnection>,
    Query(query): Query<BookQuery>,
) -> Result<Json<Bootstrap>, ApiError> {
    let (page, page_size) = query.pagination();
    let book_page = books::find_page(&db, page, page_size, None).await?;
    Ok(Json(bootstrap::find(&db, book_page).await?))
}
