//! IQBK API 应用库。
//!
//! 按照 routes → controllers → services → entities 的方向组织代码：
//! HTTP 路由与请求处理、业务查询、数据库模型各自独立。
//!
//! Rust 新手可以先从 `routes` 看到外部接口，再沿模块引用进入
//! `controllers`（HTTP 参数与响应）、`services`（业务与查询）和
//! `entities`（数据库表映射）。

pub mod config;
pub mod controllers;
pub mod db;
pub mod entities;
pub mod error;
pub mod models;
pub mod routes;
pub mod services;
