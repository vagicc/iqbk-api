//! `book_chapters_content` 表对应的章节正文数据结构。
//!
//! 章节正文体积大，和目录分开存放；
//! 目录接口因此不会把整本书的正文一起查出来。

use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
/// 章节正文及更新时间的数据结构。
pub struct BookChapterContent {
    /// 对应章节主键。
    pub chapter_id: i32,
    /// 完整章节正文。
    pub content: String,
    /// Unix 秒更新时间。
    pub last_time: Option<i64>,
}
