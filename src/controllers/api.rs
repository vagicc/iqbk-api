//! IQBK JSON API 的 HTTP 控制器。
//!
//! 控制器负责 HTTP 路由、参数校验与状态码；具体查询交给 services 层。

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use sea_orm::DatabaseConnection;

use crate::{
    error::ApiError,
    models::{Bootstrap, CommentQuery, SearchQuery},
    services::catalog,
};

pub async fn health(
    State(db): State<DatabaseConnection>,
) -> Result<Json<serde_json::Value>, ApiError> {
    db.ping().await?;
    Ok(Json(serde_json::json!({ "status": "ok" })))
}

pub async fn bootstrap(State(db): State<DatabaseConnection>) -> Result<Json<Bootstrap>, ApiError> {
    Ok(Json(catalog::bootstrap(&db).await?))
}

pub async fn books(
    State(db): State<DatabaseConnection>,
) -> Result<Json<Vec<crate::models::Book>>, ApiError> {
    Ok(Json(catalog::find_books(&db, None).await?))
}

pub async fn book(
    State(db): State<DatabaseConnection>,
    Path(id): Path<i32>,
) -> Result<Json<crate::models::Book>, ApiError> {
    catalog::find_books(&db, Some(id))
        .await?
        .into_iter()
        .next()
        .map(Json)
        .ok_or(ApiError::NotFound("book not found"))
}

pub async fn book_chapters(
    State(db): State<DatabaseConnection>,
    Path(book_id): Path<i32>,
) -> Result<Json<Vec<crate::models::BookChapter>>, ApiError> {
    Ok(Json(
        catalog::find_chapters(&db, Some(book_id), None, false).await?,
    ))
}

pub async fn chapter(
    State(db): State<DatabaseConnection>,
    Path(id): Path<i32>,
) -> Result<Json<crate::models::BookChapter>, ApiError> {
    catalog::find_chapters(&db, None, Some(id), true)
        .await?
        .into_iter()
        .next()
        .map(Json)
        .ok_or(ApiError::NotFound("chapter not found or unpublished"))
}

pub async fn articles(
    State(db): State<DatabaseConnection>,
) -> Result<Json<Vec<crate::models::Article>>, ApiError> {
    Ok(Json(catalog::find_articles(&db, None, false).await?))
}

pub async fn article(
    State(db): State<DatabaseConnection>,
    Path(id): Path<i32>,
) -> Result<Json<crate::models::Article>, ApiError> {
    catalog::find_articles(&db, Some(id), true)
        .await?
        .into_iter()
        .next()
        .map(Json)
        .ok_or(ApiError::NotFound("article not found"))
}

pub async fn book_categories(
    State(db): State<DatabaseConnection>,
) -> Result<Json<Vec<String>>, ApiError> {
    Ok(Json(catalog::find_categories(&db, true).await?))
}

pub async fn article_categories(
    State(db): State<DatabaseConnection>,
) -> Result<Json<Vec<String>>, ApiError> {
    Ok(Json(catalog::find_categories(&db, false).await?))
}

pub async fn comments(
    State(db): State<DatabaseConnection>,
    Query(query): Query<CommentQuery>,
) -> Result<Json<Vec<crate::models::Comment>>, ApiError> {
    Ok(Json(catalog::find_comments(&db, &query).await?))
}

pub async fn search(
    State(db): State<DatabaseConnection>,
    Query(query): Query<SearchQuery>,
) -> Result<Json<crate::models::SearchOutcome>, ApiError> {
    let term = query.q.trim();
    if term.is_empty() {
        return Err(ApiError::BadRequest("query parameter q must not be empty"));
    }

    Ok(Json(catalog::search(&db, term).await?))
}

/// 登录与注册 API 仅保留路由，认证能力尚未实现。
pub async fn auth_not_implemented() -> (StatusCode, Json<serde_json::Value>) {
    (
        StatusCode::NOT_IMPLEMENTED,
        Json(serde_json::json!({ "error": "authentication API is not implemented yet" })),
    )
}

#[cfg(test)]
mod tests {
    use crate::models::CommentTarget;

    #[test]
    fn comment_target_json_matches_the_frontend_enum() {
        let book = serde_json::to_value(CommentTarget::Book(7)).unwrap();
        let article = serde_json::to_value(CommentTarget::Article(9)).unwrap();
        assert_eq!(book, serde_json::json!({"Book": 7}));
        assert_eq!(article, serde_json::json!({"Article": 9}));
    }
}
