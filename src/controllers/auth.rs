//! 认证占位接口控制器。

use axum::{Json, http::StatusCode};

/// 登录与注册尚未实现，保留路由以便前端联调。
pub async fn not_implemented() -> (StatusCode, Json<serde_json::Value>) {
    (
        StatusCode::NOT_IMPLEMENTED,
        Json(serde_json::json!({ "error": "authentication API is not implemented yet" })),
    )
}
