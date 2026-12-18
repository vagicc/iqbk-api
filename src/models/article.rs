//! `article` 表对应的 API DTO。

use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub struct Article {
    pub id: i32,
    pub title: String,
    pub cover: Option<String>,
    pub summary: Option<String>,
    pub seo_title: Option<String>,
    pub seo_keywords: Option<String>,
    pub seo_description: Option<String>,
    pub category_id: Option<i32>,
    pub category: Option<String>,
    pub columns_id: i32,
    pub available: i16,
    pub nav_id: Option<i32>,
    pub visit: i64,
    pub collect: i64,
    pub share: i64,
    pub user_id: Option<i32>,
    pub username: Option<String>,
    pub create: i64,
    pub last_time: i64,
    pub content: String,
}
