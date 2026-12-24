//! 跨表搜索 HTTP 控制器。

use axum::{Json, extract::{Query, State}};
use sea_orm::DatabaseConnection;

use crate::{error::ApiError, models::{SearchOutcome, SearchQuery}, services::search};

/// 校验搜索词并调用跨表搜索服务。
pub async fn search(
    State(db): State<DatabaseConnection>,
    Query(query): Query<SearchQuery>,
) -> Result<Json<SearchOutcome>, ApiError> {
    let term = query.q.trim();
    if term.is_empty() {
        return Err(ApiError::BadRequest("query parameter q must not be empty"));
    }
    Ok(Json(search::find(&db, term).await?))
}
