//! 图书表 HTTP 控制器。
//!
//! 列表接口支持 `page`、`page_size`、`category` 三个查询参数；
//! 参数会先经过 [`BookQuery`] 规范化，再由服务层执行分页查询。
//!
//! [`BookQuery`]: crate::models::BookQuery

use axum::{
    Json,
    extract::{Query, State},
};
use sea_orm::DatabaseConnection;

use crate::{
    error::ApiError,
    models::{Book, BookPage, BookQuery},
    services::books,
};

/// 按页返回图书；可通过 `category` 可选筛选分类。
///
/// `Query(query)` 会把 URL 查询串反序列化成结构体，
/// 例如 `?page=2&page_size=18&category=科幻`。
pub async fn list(
    State(db): State<DatabaseConnection>,
    Query(query): Query<BookQuery>,
) -> Result<Json<BookPage>, ApiError> {
    let (page, page_size) = query.pagination();
    Ok(Json(
        books::find_page(&db, page, page_size, query.category_filter()).await?,
    ))
}

/// 根据路径中的图书 ID 返回单本图书。
pub async fn detail(
    State(db): State<DatabaseConnection>,
    axum::extract::Path(id): axum::extract::Path<i32>,
) -> Result<Json<Book>, ApiError> {
    // 服务层返回 `Vec`，详情接口只取第一条；没有数据就是 404。
    books::find(&db, Some(id))
        .await?
        .into_iter()
        .next()
        .map(Json)
        .ok_or(ApiError::NotFound("book not found"))
}
