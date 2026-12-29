//! 跨表搜索 HTTP 控制器。
//!
//! 搜索属于“昂贵接口”：数据库要对多列做模糊匹配。
//! 因此这里先限制关键词长度，服务层还会限制返回条数，
//! 限流中间件也会对 `/api/search` 单独计数。

use axum::{
    Json,
    extract::{Query, State},
};
use sea_orm::DatabaseConnection;

use crate::{
    error::ApiError,
    models::{SearchOutcome, SearchQuery},
    services::search,
};

/// 校验搜索词并调用跨表搜索服务。
pub async fn search(
    State(db): State<DatabaseConnection>,
    Query(query): Query<SearchQuery>,
) -> Result<Json<SearchOutcome>, ApiError> {
    let term = query.q.trim();
    if term.is_empty() {
        return Err(ApiError::BadRequest("query parameter q must not be empty"));
    }
    if term.chars().count() > search::MAX_TERM_CHARS {
        return Err(ApiError::BadRequest(
            "query parameter q must not exceed 64 characters",
        ));
    }
    // NUL 字符会让 PostgreSQL 文本函数报错，直接按非法参数处理。
    if term.contains('\0') {
        return Err(ApiError::BadRequest(
            "query parameter q contains invalid characters",
        ));
    }
    Ok(Json(search::find(&db, term).await?))
}
