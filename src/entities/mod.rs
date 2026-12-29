//! SeaORM 数据库实体：每个模块对应一张 PostgreSQL 表。
//!
//! Entity 用于描述表结构和生成查询。它不等同于 HTTP 响应 DTO；
//! 服务层负责把 Entity 的 `Model` 转换成 `models` 中的公开数据结构。
//!
//! # 读实体文件时的三个关键点
//!
//! 1. `#[derive(DeriveEntityModel)]` 会根据字段自动生成 `Entity`、`Column`、
//!    `ActiveModel` 等类型，所以文件里看不到手写的 SQL；
//! 2. `#[sea_orm(table_name = "...")]` 把结构体绑定到真实表名；
//! 3. `Relation` 目前都是空枚举——项目里的跨表查询通过显式两次查询完成，
//!    没有使用 SeaORM 的关联加载。
//!
//! # 给 Rust 新手
//!
//! * `Option<T>` 对应数据库的 `NULL`；
//! * `DateTimeWithTimeZone` 对应 PostgreSQL 的 `TIMESTAMPTZ`；
//! * `ActiveModel` 表示“准备写入的一行”，字段是 `Set(value)` 或 `NotSet`，
//!   因此可以只更新部分列而不会覆盖其他列。

pub mod article;
pub mod article_category;
pub mod article_content;
pub mod book_category;
pub mod book_chapters;
pub mod book_chapters_content;
pub mod books;
pub mod collect;
pub mod comment;
pub mod email_bind_code;
pub mod password_reset_code;
pub mod users;
