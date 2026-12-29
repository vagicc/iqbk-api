//! API 错误到 HTTP JSON 响应的统一转换。
//!
//! # 这个模块解决什么问题
//!
//! 控制器和服务的返回值统一是 `Result<T, ApiError>`：
//! 成功时把 `T` 交给 Axum 序列化成 JSON，失败时把 [`ApiError`] 变成
//! “合适的 HTTP 状态码 + 固定的 JSON 错误体”。
//!
//! 这样每个接口都不需要自己拼 `Response`，也不会不小心把数据库报错
//! 原文（可能包含表名、SQL 片段）返回给外部用户。
//!
//! # 给 Rust 新手
//!
//! * `enum` 用来穷举“所有可能的错误”，编译器会要求 `match` 覆盖每一种情况；
//! * `impl Trait for Type` 是 Rust 的“为类型实现某个能力”的写法，
//!   这里实现 [`IntoResponse`]，Axum 就能把错误直接当作 HTTP 响应返回；
//! * `?` 运算符会自动调用 `From` 把一种错误转换成另一种错误。

use axum::{
    Json,
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use serde::Serialize;

/// 客户端可见的错误响应格式。
///
/// 例如 401 时返回：`{"error": "invalid or expired token"}`。
#[derive(Serialize)]
pub struct ErrorBody {
    /// 面向客户端的错误说明；数据库内部细节不会暴露在这里。
    pub error: String,
}

/// API 层错误。
///
/// 每个变体对应一个 HTTP 状态码。数据库错误只写进服务日志，
/// 对外统一返回 500，避免泄露内部结构。
pub enum ApiError {
    /// 401：没有登录、令牌无效或账号状态异常。
    Unauthorized(&'static str),
    /// 403：已登录但没有权限执行该操作。
    Forbidden(&'static str),
    /// 404：请求的资源不存在。
    NotFound(&'static str),
    /// 400：请求参数不合法，例如缺少配对参数或内容为空。
    BadRequest(&'static str),
    /// 429：请求过于频繁，被限流器拒绝；数字表示建议等待的秒数。
    TooManyRequests(&'static str, u64),
    /// 500：服务端配置或运行时错误，详情只写日志。
    Internal(&'static str),
    /// 500：数据库连接、查询或类型解码错误。
    Database(sea_orm::DbErr),
}

/// 让 `?` 能把 SeaORM 的数据库错误自动转成 [`ApiError::Database`]。
///
/// 例如服务里写 `entity.find().all(db).await?` 时，
/// 数据库报错会自动变成 500 响应，而不需要手写 `map_err`。
impl From<sea_orm::DbErr> for ApiError {
    fn from(error: sea_orm::DbErr) -> Self {
        Self::Database(error)
    }
}

/// 把 [`ApiError`] 转换成 Axum 能直接返回的 HTTP 响应。
impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let mut retry_after = None;
        let (status, message) = match self {
            Self::Unauthorized(message) => (StatusCode::UNAUTHORIZED, message),
            Self::Forbidden(message) => (StatusCode::FORBIDDEN, message),
            Self::NotFound(message) => (StatusCode::NOT_FOUND, message),
            Self::BadRequest(message) => (StatusCode::BAD_REQUEST, message),
            Self::TooManyRequests(message, seconds) => {
                retry_after = Some(seconds);
                (StatusCode::TOO_MANY_REQUESTS, message)
            }
            Self::Internal(message) => {
                // 内部错误对客户端隐藏细节，只保留一句通用说明。
                tracing::error!(error = message, "internal server error");
                (StatusCode::INTERNAL_SERVER_ERROR, "internal server error")
            }
            Self::Database(error) => {
                tracing::error!(error = %error, "database query failed");
                (StatusCode::INTERNAL_SERVER_ERROR, "database request failed")
            }
        };

        let mut response = (
            status,
            Json(ErrorBody {
                error: message.to_string(),
            }),
        )
            .into_response();
        // 429 额外带上 Retry-After，告诉客户端“多少秒后再试”。
        if let Some(seconds) = retry_after {
            response
                .headers_mut()
                .insert(header::RETRY_AFTER, HeaderValue::from(seconds));
        }
        response
    }
}
