//! `book_chapters` 表对应的 API DTO。正文仍由详情查询填充。

use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub struct BookChapter {
    pub id: i32,
    pub book_id: i32,
    pub book_name: Option<String>,
    pub author: Option<String>,
    pub title: String,
    pub content: String,
    pub visit: i64,
    pub previous: Option<i32>,
    pub next: Option<i32>,
    pub publish: bool,
    pub create_id: Option<i32>,
    pub create: i64,
    pub last_time: i64,
}
