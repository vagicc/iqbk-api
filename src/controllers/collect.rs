//! 收藏 API 控制器。
//!
//! 收藏接口都需要登录：先从请求头解析当前用户，再把用户 ID 交给服务层。
//! 这样服务层不需要关心 HTTP，也能单独做单元测试。
//!
//! # 为什么不在每个处理函数里重复解析令牌
//!
//! 下面抽了一个 `current_user_id` 小函数。它是普通 `async fn`，
//! 不是 Axum 提取器，所以可以在任意处理函数里调用，减少重复代码。

use axum::{
    Json,
    extract::{Query, State},
    http::HeaderMap,
};
use sea_orm::DatabaseConnection;

use crate::{
    error::ApiError,
    models::{CollectListQuery, CollectPage, CollectRequest, CollectStatus, CollectStatusQuery},
    services::{auth, collect},
};

/// 解析 Bearer 令牌并返回当前用户 ID。
async fn current_user_id(db: &DatabaseConnection, headers: &HeaderMap) -> Result<i32, ApiError> {
    let authorization = headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok());
    Ok(auth::me(db, authorization).await?.id)
}

/// 查询当前用户对指定内容的收藏状态和收藏总数。
pub async fn status(
    State(db): State<DatabaseConnection>,
    headers: HeaderMap,
    Query(query): Query<CollectStatusQuery>,
) -> Result<Json<CollectStatus>, ApiError> {
    let user_id = current_user_id(&db, &headers).await?;
    Ok(Json(collect::status(&db, user_id, &query).await?))
}

/// 添加当前用户对书籍或文章的收藏。
pub async fn create(
    State(db): State<DatabaseConnection>,
    headers: HeaderMap,
    Json(request): Json<CollectRequest>,
) -> Result<Json<CollectStatus>, ApiError> {
    let user_id = current_user_id(&db, &headers).await?;
    Ok(Json(collect::create(&db, user_id, &request).await?))
}

/// 删除当前用户对书籍或文章的收藏。
pub async fn delete(
    State(db): State<DatabaseConnection>,
    headers: HeaderMap,
    Json(request): Json<CollectRequest>,
) -> Result<Json<CollectStatus>, ApiError> {
    let user_id = current_user_id(&db, &headers).await?;
    Ok(Json(collect::delete(&db, user_id, &request).await?))
}

/// 查询当前用户的收藏列表，支持类型过滤和 keyset 游标。
pub async fn list(
    State(db): State<DatabaseConnection>,
    headers: HeaderMap,
    Query(query): Query<CollectListQuery>,
) -> Result<Json<CollectPage>, ApiError> {
    let user_id = current_user_id(&db, &headers).await?;
    Ok(Json(collect::list(&db, user_id, &query).await?))
}
