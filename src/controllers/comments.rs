//! 评论表 HTTP 控制器。

use axum::{Json, extract::{Query, State}};
use sea_orm::DatabaseConnection;

use crate::{error::ApiError, models::{Comment, CommentQuery}, services::comments};

/// 根据可选的评论目标筛选评论。
pub async fn list(
    State(db): State<DatabaseConnection>,
    Query(query): Query<CommentQuery>,
) -> Result<Json<Vec<Comment>>, ApiError> {
    Ok(Json(comments::find(&db, &query).await?))
}
