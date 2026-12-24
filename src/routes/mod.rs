//! 应用路由注册。
//!
//! 每个入口把 URL 映射到一个独立控制器函数。
//! Axum 会根据泛型状态类型找到共享的 `DatabaseConnection`。

use axum::{Router, routing::get};
use sea_orm::DatabaseConnection;

/// 注册全部 API 端点。
///
/// 控制器只负责提取参数并生成响应，具体查询位于 `services` 模块。
pub fn router() -> Router<DatabaseConnection> {
    Router::new()
        .route("/api/health", get(crate::controllers::health::health))
        .route("/api/bootstrap", get(crate::controllers::bootstrap::get))
        .route("/api/books", get(crate::controllers::books::list))
        .route("/api/books/{id}", get(crate::controllers::books::detail))
        .route(
            "/api/books/{id}/chapters",
            get(crate::controllers::chapters::for_book),
        )
        .route("/api/chapters/{id}", get(crate::controllers::chapters::detail))
        .route("/api/articles", get(crate::controllers::articles::list))
        .route("/api/articles/{id}", get(crate::controllers::articles::detail))
        .route(
            "/api/categories/books",
            get(crate::controllers::categories::books),
        )
        .route(
            "/api/categories/articles",
            get(crate::controllers::categories::articles),
        )
        .route("/api/comments", get(crate::controllers::comments::list))
        .route("/api/search", get(crate::controllers::search::search))
        .route(
            "/api/auth/login",
            axum::routing::post(crate::controllers::auth::not_implemented),
        )
        .route(
            "/api/auth/register",
            axum::routing::post(crate::controllers::auth::not_implemented),
        )
}
