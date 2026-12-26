//! 服务层模块。
//!
//! 每张主要数据表对应一个独立服务文件；跨表聚合放在专门的聚合服务中。

pub mod articles;
pub mod auth;
pub mod bootstrap;
pub mod books;
pub mod categories;
pub mod chapters;
pub mod comments;
pub mod search;
