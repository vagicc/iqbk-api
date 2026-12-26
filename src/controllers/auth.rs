//! 用户认证 HTTP 控制器。

use axum::{
    Json,
    extract::State,
    http::HeaderMap,
};
use sea_orm::DatabaseConnection;

use crate::{
    error::ApiError,
    models::{AuthResponse, AuthUser, LoginRequest, RegisterRequest},
    services::auth,
};

/// 注册用户并返回登录令牌。
pub async fn register(
    State(db): State<DatabaseConnection>,
    Json(request): Json<RegisterRequest>,
) -> Result<Json<AuthResponse>, ApiError> {
    Ok(Json(auth::register(&db, request).await?))
}

/// 校验用户名密码并返回登录令牌。
pub async fn login(
    State(db): State<DatabaseConnection>,
    Json(request): Json<LoginRequest>,
) -> Result<Json<AuthResponse>, ApiError> {
    Ok(Json(auth::login(&db, request).await?))
}

/// 根据 Authorization Bearer Token 返回当前用户。
pub async fn me(
    State(db): State<DatabaseConnection>,
    headers: HeaderMap,
) -> Result<Json<AuthUser>, ApiError> {
    let authorization = headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok());
    Ok(Json(auth::me(&db, authorization).await?))
}
