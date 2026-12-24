//! `comment` 表对应的 API DTO 和评论目标类型。

use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
/// 评论列表接口使用的 DTO。
pub struct Comment {
    /// 评论主键。
    pub id: i32,
    /// 评论所属目标。
    pub target: CommentTarget,
    /// 评论人展示名。
    pub author: String,
    /// 评论正文。
    pub content: String,
    /// Unix 秒时间戳。
    pub create_time: i64,
}

#[derive(Clone, Debug, Serialize)]
/// 评论的目标类型及目标主键。
pub enum CommentTarget {
    /// 图书评论，携带图书主键。
    Book(i32),
    /// 文章评论，携带文章主键。
    Article(i32),
}
