//! 应用路由注册。
//!
//! 每个入口把 URL 映射到一个独立控制器函数。
//! Axum 会根据泛型状态类型找到共享的 `DatabaseConnection`。
//!
//! # 这些符号是什么意思
//!
//! * `Router<DatabaseConnection>`：路由表，处理函数可以提取
//!   `State<DatabaseConnection>`；
//! * `{id}`：路径参数，控制器用 `Path<i32>` 取出来；
//! * `get(...)` / `post(...)` / `delete(...)`：HTTP 方法对应的处理函数；
//! * `.route(...)` 可以链式调用，因为每个方法都返回 `Self`。
//!
//! # 给 Rust 新手
//!
//! `.merge()` 把两个路由表合并；本项目只有一个路由表，
//! 但保留这个写法，方便以后按业务拆成多个 `Router`。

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
        .route(
            "/api/chapters/{id}",
            get(crate::controllers::chapters::detail),
        )
        .route("/api/articles", get(crate::controllers::articles::list))
        .route(
            "/api/articles/{id}",
            get(crate::controllers::articles::detail),
        )
        .route(
            "/api/categories/books",
            get(crate::controllers::categories::books),
        )
        .route(
            "/api/categories/articles",
            get(crate::controllers::categories::articles),
        )
        .route(
            "/api/comments",
            get(crate::controllers::comments::list).post(crate::controllers::comments::create),
        )
        .route(
            "/api/comments/{target_type}/{id}",
            axum::routing::delete(crate::controllers::comments::delete),
        )
        .route(
            "/api/collect",
            get(crate::controllers::collect::list)
                .post(crate::controllers::collect::create)
                .delete(crate::controllers::collect::delete),
        )
        .route(
            "/api/collect/status",
            get(crate::controllers::collect::status),
        )
        .route("/api/search", get(crate::controllers::search::search))
        .route(
            "/api/auth/login",
            axum::routing::post(crate::controllers::auth::login),
        )
        .route(
            "/api/auth/register",
            axum::routing::post(crate::controllers::auth::register),
        )
        .route(
            "/api/auth/forgot-password",
            axum::routing::post(crate::controllers::auth::forgot_password),
        )
        .route(
            "/api/auth/reset-password",
            axum::routing::post(crate::controllers::auth::reset_password),
        )
        .route("/api/auth/me", get(crate::controllers::auth::me))
        .route(
            "/api/auth/me/nickname",
            axum::routing::post(crate::controllers::auth::update_nickname),
        )
        .route(
            "/api/auth/me/password",
            axum::routing::post(crate::controllers::auth::change_password),
        )
        .route(
            "/api/auth/me/email/code",
            axum::routing::post(crate::controllers::auth::send_email_code),
        )
        .route(
            "/api/auth/me/email/verify",
            axum::routing::post(crate::controllers::auth::verify_email),
        )
}
