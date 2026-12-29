//! HTTP 控制器模块。
//!
//! “控制器”是 HTTP 与业务之间的薄层：
//! 它只负责参数提取、调用服务和组装响应，不写 SQL。
//!
//! 每个业务表一个文件，便于定位；跨表功能（搜索、启动聚合）单独放置。
//!
//! # 给 Rust 新手
//!
//! `pub mod xxx;` 会把同目录下的 `xxx.rs` 声明为公开子模块。
//! 只有声明过的模块，编译器才会编译它，其他代码也才能通过路径访问它。

pub mod articles;
pub mod auth;
pub mod books;
pub mod bootstrap;
pub mod categories;
pub mod chapters;
pub mod collect;
pub mod comments;
pub mod health;
pub mod search;
