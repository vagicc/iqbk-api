//! 用户认证请求和响应数据。
//!
//! 同一个用户信息在不同场景下需要不同的字段：
//! * `RegisterRequest` / `LoginRequest`：只用于接收 JSON（`Deserialize`）；
//! * `AuthUser` / `AuthResponse`：只用于返回 JSON（`Serialize`）。
//!
//! # 给 Rust 新手
//!
//! `#[derive(Deserialize)]` 表示“能从 JSON 解析成这个结构体”。
//! 如果服务端误把密码哈希放进 `AuthUser`，它就会被序列化给客户端；
//! 所以这里刻意只保留公开字段。

use serde::{Deserialize, Serialize};

/// 注册接口的请求体。
#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    /// 登录名，唯一。
    pub username: String,
    /// 展示昵称；不填时使用登录名。
    pub nickname: Option<String>,
    /// 明文密码，只在本次请求中出现，服务端会立刻哈希。
    pub password: String,
    /// 可选邮箱。
    pub email: Option<String>,
}

/// 登录接口的请求体。
#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    /// 登录名。
    pub username: String,
    /// 明文密码。
    pub password: String,
}

/// 对外返回的用户信息。
#[derive(Clone, Debug, Serialize)]
pub struct AuthUser {
    /// 用户主键。
    pub id: i32,
    /// 登录名。
    pub username: String,
    /// 昵称。
    pub nickname: String,
    /// 邮箱。
    pub email: Option<String>,
    /// 头像地址。
    pub avatar: Option<String>,
    /// 角色：0=普通用户，1=管理员（与后台约定一致）。
    pub role: i16,
    /// 状态：1=正常，其他值表示停用。
    pub status: i16,
    /// 邮箱是否已通过验证码验证。
    pub email_verified: bool,
}

/// 注册/登录成功后的响应。
#[derive(Clone, Debug, Serialize)]
pub struct AuthResponse {
    /// JWT，后续请求放在 `Authorization: Bearer <token>`。
    pub token: String,
    /// 当前用户信息。
    pub user: AuthUser,
}

/// 申请找回密码的请求体。
#[derive(Debug, Deserialize)]
pub struct ForgotPasswordRequest {
    /// 用户名或邮箱，二者填一个即可。
    pub account: String,
}

/// 申请找回密码的响应。
///
/// 无论账号是否存在，`message` 都相同，避免攻击者用它判断账号是否注册。
#[derive(Debug, Serialize)]
pub struct ForgotPasswordResponse {
    /// 面向用户的统一提示。
    pub message: String,
    /// 仅开发模式返回验证码，方便本地联调；生产环境不返回。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dev_code: Option<String>,
    /// 开发模式提示文案。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dev_hint: Option<String>,
}

/// 提交新密码的请求体。
#[derive(Debug, Deserialize)]
pub struct ResetPasswordRequest {
    /// 申请时使用的用户名或邮箱。
    pub account: String,
    /// 收到的 6 位验证码。
    pub code: String,
    /// 新密码，8~128 字节。
    pub new_password: String,
}

/// 修改昵称的请求体。
#[derive(Debug, Deserialize)]
pub struct UpdateNicknameRequest {
    /// 新昵称，1~50 字符。
    pub nickname: String,
}

/// 修改密码的请求体（已登录用户在个人中心使用）。
#[derive(Debug, Deserialize)]
pub struct ChangePasswordRequest {
    /// 当前密码，用于二次确认。
    pub old_password: String,
    /// 新密码，8~128 字节。
    pub new_password: String,
}

/// 申请邮箱绑定验证码的请求体。
#[derive(Debug, Deserialize)]
pub struct SendEmailCodeRequest {
    /// 待绑定的目标邮箱。
    pub email: String,
}

/// 提交邮箱验证码完成绑定的请求体。
#[derive(Debug, Deserialize)]
pub struct VerifyEmailRequest {
    /// 申请验证码时填写的目标邮箱。
    pub email: String,
    /// 收到的 6 位验证码。
    pub code: String,
}

/// 通用消息响应。
#[derive(Debug, Serialize)]
pub struct MessageResponse {
    /// 面向用户的提示。
    pub message: String,
}
