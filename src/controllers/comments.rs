//! 评论表 HTTP 控制器。
//!
//! 三个接口：
//! * `GET /api/comments`：读取已发布评论，可按目标筛选；
//! * `POST /api/comments`：登录用户发表评论或回复；
//! * `DELETE /api/comments/{target_type}/{id}`：软删除自己的评论。
//!
//! # 给 Rust 新手
//!
//! * `ConnectInfo<SocketAddr>` 由 `main` 里的
//!   `into_make_service_with_connect_info` 注入，表示 TCP 连接的对端地址；
//! * `HeaderMap` 用于读取 `Authorization`、`User-Agent` 等请求头；
//! * `Json(request)` 必须是处理函数的**最后一个参数**，因为它要读取请求体。

use std::net::SocketAddr;

use axum::{
    Json,
    extract::{ConnectInfo, Path, Query, State},
    http::HeaderMap,
};
use sea_orm::DatabaseConnection;

use crate::{
    error::ApiError,
    models::{Comment, CommentQuery, CreateCommentRequest},
    rate_limit,
    services::{auth, comments},
};

/// 根据可选的评论目标筛选评论。
///
/// 同时传 `target_type` 和 `target_id` 时返回该内容的评论；
/// 都不传时返回全站最近的一批评论（有数量上限）。
pub async fn list(
    State(db): State<DatabaseConnection>,
    Query(query): Query<CommentQuery>,
) -> Result<Json<Vec<Comment>>, ApiError> {
    Ok(Json(comments::find(&db, &query).await?))
}

/// 当前登录用户发表评论或回复。
///
/// 客户端 IP 优先取真实连接地址；只有配置了代理信任时才读代理头，
/// 避免伪造 `X-Forwarded-For` 绕过限流。
pub async fn create(
    State(db): State<DatabaseConnection>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Json(request): Json<CreateCommentRequest>,
) -> Result<Json<Comment>, ApiError> {
    let user = auth::me(&db, authorization(&headers)).await?;
    let client_ip = rate_limit::client_ip(&headers, peer);
    let user_agent = headers
        .get(axum::http::header::USER_AGENT)
        .and_then(|value| value.to_str().ok());
    Ok(Json(
        comments::create(&db, &user, &request, Some(&client_ip), user_agent).await?,
    ))
}

/// 当前登录用户软删除自己的评论。
///
/// “软删除”指把状态改成 3，而不是从数据库物理删除，便于审计和恢复。
pub async fn delete(
    State(db): State<DatabaseConnection>,
    headers: HeaderMap,
    Path((target_type, id)): Path<(String, i64)>,
) -> Result<Json<Comment>, ApiError> {
    let user = auth::me(&db, authorization(&headers)).await?;
    Ok(Json(comments::delete(&db, &user, &target_type, id).await?))
}

/// 读取 `Authorization` 请求头。
///
/// 返回 `Option<&str>`：没有这个头时返回 `None`，由服务层决定如何报错。
fn authorization(headers: &HeaderMap) -> Option<&str> {
    headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
}
