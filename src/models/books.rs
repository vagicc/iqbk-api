//! `books` 表对应的 API DTO。

use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub struct Book {
    pub id: i32,
    pub name: String,
    pub author: Option<String>,
    pub publisher: Option<String>,
    pub front_cover: Option<String>,
    pub price: f64,
    pub category_id: Option<i32>,
    pub category: Option<String>,
    pub description: Option<String>,
    pub finish: bool,
    pub collect: i64,
    pub seo_title: Option<String>,
    pub seo_keywords: Option<String>,
    pub seo_description: Option<String>,
    pub create_id: Option<i32>,
    pub create_time: i64,
}
