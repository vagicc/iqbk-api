//! 用户认证 HTTP 控制器。
//!
//! 注册和登录不需要令牌；`me` 需要客户端在请求头里带上：
//!
//! ```text
//! Authorization: Bearer <登录接口返回的 token>
//! ```
//!
//! # 给 Rust 新手
//!
//! `HeaderMap` 是请求头集合。取不到某个头时返回 `None`，
//! 服务层会把 `None` 当成“未登录”，最终变成 401 响应。

use axum::{Json, extract::State, http::HeaderMap};
use sea_orm::DatabaseConnection;

use crate::{
    error::ApiError,
    models::{
        AuthResponse, AuthUser, ChangePasswordRequest, ForgotPasswordRequest,
        ForgotPasswordResponse, LoginRequest, MessageResponse, RegisterRequest, ResetPasswordRequest,
        SendEmailCodeRequest, UpdateNicknameRequest, VerifyEmailRequest,
    },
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
    Ok(Json(auth::me(&db, authorization(&headers)).await?))
}

/// 当前登录用户修改昵称（每 6 个月最多一次）。
pub async fn update_nickname(
    State(db): State<DatabaseConnection>,
    headers: HeaderMap,
    Json(request): Json<UpdateNicknameRequest>,
) -> Result<Json<AuthUser>, ApiError> {
    Ok(Json(
        auth::update_nickname(&db, authorization(&headers), request).await?,
    ))
}

/// 当前登录用户修改密码：校验旧密码后签发新令牌。
pub async fn change_password(
    State(db): State<DatabaseConnection>,
    headers: HeaderMap,
    Json(request): Json<ChangePasswordRequest>,
) -> Result<Json<AuthResponse>, ApiError> {
    Ok(Json(
        auth::change_password(&db, authorization(&headers), request).await?,
    ))
}

/// 当前登录用户申请邮箱绑定验证码。
pub async fn send_email_code(
    State(db): State<DatabaseConnection>,
    headers: HeaderMap,
    Json(request): Json<SendEmailCodeRequest>,
) -> Result<Json<ForgotPasswordResponse>, ApiError> {
    Ok(Json(
        auth::send_email_code(&db, authorization(&headers), request).await?,
    ))
}

/// 当前登录用户提交验证码完成邮箱绑定。
pub async fn verify_email(
    State(db): State<DatabaseConnection>,
    headers: HeaderMap,
    Json(request): Json<VerifyEmailRequest>,
) -> Result<Json<AuthUser>, ApiError> {
    Ok(Json(
        auth::verify_email(&db, authorization(&headers), request).await?,
    ))
}

/// 读取 `Authorization` 请求头。
///
/// 返回 `Option<&str>`：没有这个头时返回 `None`，由服务层决定如何报错。
fn authorization(headers: &HeaderMap) -> Option<&str> {
    headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
}

/// 申请找回密码：生成验证码。
///
/// 无论账号是否存在都返回同样的提示；开发模式下额外返回验证码。
pub async fn forgot_password(
    State(db): State<DatabaseConnection>,
    Json(request): Json<ForgotPasswordRequest>,
) -> Result<Json<ForgotPasswordResponse>, ApiError> {
    Ok(Json(auth::request_password_reset(&db, &request).await?))
}

/// 使用验证码设置新密码。
pub async fn reset_password(
    State(db): State<DatabaseConnection>,
    Json(request): Json<ResetPasswordRequest>,
) -> Result<Json<MessageResponse>, ApiError> {
    Ok(Json(auth::reset_password(&db, &request).await?))
}
