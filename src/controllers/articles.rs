//! 文章表 HTTP 控制器。
//!
//! # 控制器在项目中的位置
//!
//! 一次请求的生命周期是：
//! `routes` 匹配 URL → `controllers` 提取参数 → `services` 查数据库 → 返回 JSON。
//!
//! 控制器只做三件事：
//! 1. 从请求里取出参数（`State`、`Path`、`Query`、`Json` 等提取器）；
//! 2. 调用服务层完成业务；
//! 3. 把结果包装成 `Json`。
//!
//! # 给 Rust 新手
//!
//! * `State(db)` 是 Axum 的“共享状态”提取器，克隆自 `main` 里注册的连接池；
//! * `Path(id): Path<i32>` 把 URL 里的 `{id}` 解析成 `i32`，解析失败自动返回 400；
//! * 返回类型 `Result<Json<T>, ApiError>` 中，`?` 会把服务层错误直接变成响应。

use axum::{
    Json,
    extract::{Path, State},
};
use sea_orm::DatabaseConnection;

use crate::{error::ApiError, models::Article, services::articles};

/// 返回文章列表；列表接口不读取正文。
pub async fn list(State(db): State<DatabaseConnection>) -> Result<Json<Vec<Article>>, ApiError> {
    Ok(Json(articles::find(&db, None, false).await?))
}

/// 根据文章 ID 返回详情。
///
/// 详情接口会读取正文，因此 `with_content` 传 `true`。
pub async fn detail(
    State(db): State<DatabaseConnection>,
    Path(id): Path<i32>,
) -> Result<Json<Article>, ApiError> {
    articles::find(&db, Some(id), true)
        .await?
        .into_iter()
        .next()
        .map(Json)
        .ok_or(ApiError::NotFound("article not found"))
}
