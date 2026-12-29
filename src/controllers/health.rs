//! 健康检查 HTTP 控制器。
//!
//! 运维系统会定时请求这个接口，用来判断服务和数据库是否正常。

use axum::{Json, extract::State};
use sea_orm::DatabaseConnection;

use crate::error::ApiError;

/// 检查数据库连接是否可用。
///
/// `State(db)` 是 Axum 注入的共享数据库连接。
/// `ping()` 成功后返回约定的健康状态 JSON；失败会由 `?` 自动变成 500。
pub async fn health(
    State(db): State<DatabaseConnection>,
) -> Result<Json<serde_json::Value>, ApiError> {
    db.ping().await?;
    Ok(Json(serde_json::json!({ "status": "ok" })))
}
