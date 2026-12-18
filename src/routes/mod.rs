//! 应用路由注册。

use axum::{Router, routing::get};
use sea_orm::DatabaseConnection;

/// 注册 API 端点。具体请求处理由 controllers 层负责。
pub fn router() -> Router<DatabaseConnection> {
    Router::new()
        .route("/api/health", get(crate::controllers::api::health))
        .route("/api/bootstrap", get(crate::controllers::api::bootstrap))
        .route("/api/books", get(crate::controllers::api::books))
        .route("/api/books/{id}", get(crate::controllers::api::book))
        .route(
            "/api/books/{id}/chapters",
            get(crate::controllers::api::book_chapters),
        )
        .route("/api/chapters/{id}", get(crate::controllers::api::chapter))
        .route("/api/articles", get(crate::controllers::api::articles))
        .route("/api/articles/{id}", get(crate::controllers::api::article))
        .route(
            "/api/categories/books",
            get(crate::controllers::api::book_categories),
        )
        .route(
            "/api/categories/articles",
            get(crate::controllers::api::article_categories),
        )
        .route("/api/comments", get(crate::controllers::api::comments))
        .route("/api/search", get(crate::controllers::api::search))
        .route(
            "/api/auth/login",
            axum::routing::post(crate::controllers::api::auth_not_implemented),
        )
        .route(
            "/api/auth/register",
            axum::routing::post(crate::controllers::api::auth_not_implemented),
        )
}
