//! HTTP 控制器模块。
//!
//! 控制器只负责 HTTP 参数提取、调用对应表的服务和组装响应。
//! 每张主要数据表都有独立的控制器文件，避免多个表的接口混在一起。

pub mod articles;
pub mod auth;
pub mod books;
pub mod bootstrap;
pub mod categories;
pub mod chapters;
pub mod comments;
pub mod health;
pub mod search;
