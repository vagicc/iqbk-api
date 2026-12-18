//! `book_category` 表对应的 API 数据结构。

use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub struct BookCategory {
    pub id: i32,
    pub category: String,
    pub seo_title: Option<String>,
    pub seo_keywords: Option<String>,
    pub seo_description: Option<String>,
    pub show: Option<bool>,
    pub order_by: Option<i16>,
    pub modify_id: Option<i32>,
    pub modify_time: Option<i64>,
    pub create_id: Option<i32>,
    pub create_time: Option<i64>,
}
