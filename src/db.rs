//! SeaORM 数据库连接池初始化。
//!
//! # 为什么是“连接池”而不是一条连接
//!
//! Web 服务会同时处理很多请求，每个请求都可能查数据库。
//! 连接池会提前建立若干连接并重复使用，避免每次请求都做一次 TCP 握手。
//! `DatabaseConnection` 内部是 `Arc` 包裹的共享资源，克隆它很便宜。
//!
//! # 给 Rust 新手
//!
//! `async fn` 返回的是 `Future`，必须用 `.await` 才会真正执行。
//! `?` 会在出错时提前返回，所以成功路径可以写得很线性。

use sea_orm::{Database, DatabaseConnection, DbErr};

/// 建立 PostgreSQL 连接池并验证连接可用。
///
/// `ping()` 会真正向数据库发一次最小查询：
/// 配置错误或数据库未启动时，服务会在启动阶段就失败，而不是等到第一个请求。
pub async fn connect(database_url: &str) -> Result<DatabaseConnection, DbErr> {
    let database = Database::connect(database_url).await?;
    database.ping().await?;
    Ok(database)
}
