//! 服务层模块。
//!
//! 每个主要数据表对应一个服务文件；跨表聚合放在专门的聚合服务中。
//!
//! # 调用方向
//!
//! ```text
//! routes → controllers → services → entities
//! ```
//!
//! 依赖只能向下：服务层不 import 控制器，实体层也不 import 服务层。
//! 这种单向依赖让代码更容易理解和测试。
//!
//! # 给 Rust 新手
//!
//! Rust 模块中的 `pub` 控制可见性：
//! * `pub`：任何外部代码都能访问；
//! * `pub(crate)`：只在当前 crate 内可见；
//! * 不写：只在当前模块及其子模块可见。

pub mod articles;
pub mod auth;
pub mod books;
pub mod bootstrap;
pub mod categories;
pub mod chapters;
pub mod collect;
pub mod comments;
pub mod search;
