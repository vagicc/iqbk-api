//! `comment` 表对应的 API DTO 和评论目标类型。

use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub struct Comment {
    pub id: i32,
    pub target: CommentTarget,
    pub author: String,
    pub content: String,
    pub create_time: i64,
}

#[derive(Clone, Debug, Serialize)]
pub enum CommentTarget {
    Book(i32),
    Article(i32),
}
