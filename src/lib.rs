//! IQBK API 应用库。
//!
//! 按照 routes → controllers → services → entities 的方向组织代码：
//! HTTP 路由与请求处理、业务查询、数据库模型各自独立。
//!
//! # 新手阅读顺序
//!
//! 1. `routes`：先看系统对外提供了哪些 URL；
//! 2. `controllers`：每个 URL 接收什么参数、返回什么 DTO；
//! 3. `services`：真正的查询和业务规则；
//! 4. `entities`：数据库表长什么样；
//! 5. `models`：接口 JSON 的字段定义；
//! 6. `error` / `rate_limit` / `config`：全局机制。
//!
//! # 给 Rust 新手
//!
//! `lib.rs` 是库的根模块：`pub mod` 声明的模块才会被编译，
//! 也才能被 `main.rs` 或集成测试通过 `iqbk_api::...` 访问。

pub mod config;
pub mod controllers;
pub mod db;
pub mod entities;
pub mod error;
pub mod models;
pub mod rate_limit;
pub mod routes;
pub mod services;
