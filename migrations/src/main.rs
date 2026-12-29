//! SeaORM 迁移命令行入口。
//!
//! 运行方式：
//!
//! ```bash
//! cargo run -p migration -- status
//! cargo run -p migration -- up
//! cargo run -p migration -- down -n 1
//! ```
//!
//! `up` 会按 [`Migrator`] 中注册的顺序执行尚未应用的迁移，
//! 并把版本号记录到 `seaql_migrations` 表；再次运行不会重复执行。
//!
//! # 给 Rust 新手
//!
//! * 本包的库目标名是 `migrations`（见 `Cargo.toml` 的 `[lib]`），
//!   所以二进制里用 `migrations::Migrator` 引入迁移器；
//! * `#[tokio::main]` 让 `async fn main` 拥有异步运行时；
//! * `cli::run_cli(...)` 内部会解析命令行参数，所以不需要自己写 `match`。

use migrations::Migrator;
use sea_orm_migration::prelude::*;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    cli::run_cli(Migrator).await;
}
