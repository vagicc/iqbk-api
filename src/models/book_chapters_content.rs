//! `book_chapters_content` 表对应的章节正文数据结构。

use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub struct BookChapterContent {
    pub chapter_id: i32,
    pub content: String,
    pub last_time: Option<i64>,
}
