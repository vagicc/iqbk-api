//! API 错误到 HTTP JSON 响应的统一转换。

use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;

/// 客户端可见的错误响应格式。
#[derive(Serialize)]
pub struct ErrorBody {
    pub error: String,
}

/// API 层错误。数据库错误只记录在服务日志，不将内部细节返回给客户端。
pub enum ApiError {
    NotFound(&'static str),
    BadRequest(&'static str),
    Database(sea_orm::DbErr),
}

impl From<sea_orm::DbErr> for ApiError {
    fn from(error: sea_orm::DbErr) -> Self {
        Self::Database(error)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            Self::NotFound(message) => (StatusCode::NOT_FOUND, message.to_string()),
            Self::BadRequest(message) => (StatusCode::BAD_REQUEST, message.to_string()),
            Self::Database(error) => {
                tracing::error!(error = %error, "database query failed");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "database request failed".to_string(),
                )
            }
        };
        (status, Json(ErrorBody { error: message })).into_response()
    }
}
