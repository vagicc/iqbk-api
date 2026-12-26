//! SeaORM 数据库实体：每个模块对应一张 PostgreSQL 表。
//!
//! Entity 用于描述表结构和生成查询。它不等同于 HTTP 响应 DTO；
//! 服务层负责把 Entity 的 `Model` 转换成 `models` 中的公开数据结构。

pub mod article;
pub mod article_category;
pub mod article_content;
pub mod book_category;
pub mod book_chapters;
pub mod book_chapters_content;
pub mod books;
pub mod comment;
pub mod users;
