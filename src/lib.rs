//! IQBK API 应用库。
//!
//! 按照 routes → controllers → services → entities 的方向组织代码：
//! HTTP 路由与请求处理、业务查询、数据库模型各自独立。

pub mod config;
pub mod controllers;
pub mod db;
pub mod entities;
pub mod error;
pub mod models;
pub mod routes;
pub mod services;
