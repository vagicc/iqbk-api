//! SeaORM 数据库连接池初始化。

use sea_orm::{Database, DatabaseConnection, DbErr};

/// 建立 PostgreSQL 连接池并验证连接可用。
///
/// 连接池是可克隆的共享资源，SeaORM 会在内部复用底层连接。
pub async fn connect(database_url: &str) -> Result<DatabaseConnection, DbErr> {
    let database = Database::connect(database_url).await?;
    database.ping().await?;
    Ok(database)
}
