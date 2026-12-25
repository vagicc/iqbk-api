//! `comments` 表对应的 API DTO 和评论目标类型。

use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
/// 评论列表接口使用的 DTO。
pub struct Comment {
    /// 评论主键。
    pub id: i64,
    /// 评论所属目标。
    pub target: CommentTarget,
    /// 顶层评论主键。
    pub root_id: Option<i64>,
    ///直接父评论主键。
    pub parent_id: Option<i64>,
    /// 被回复者用户主键。
    pub reply_user_id: Option<i32>,
    /// 被回复者昵称快照。
    pub reply_username: Option<String>,
    /// 评论用户主键；游客为空。
    pub user_id: Option<i32>,
    /// 评论人展示名。
    pub author: String,
    /// 评论正文。
    pub content: String,
    /// 仅书籍评论使用的评分。
    pub rating: Option<i16>,
    /// 点赞数。
    pub like_count: i32,
    /// 回复数。
    pub reply_count: i32,
    /// 状态：0待审、1已发布、2拒绝、3已删除。
    pub status: i16,
    /// 是否置顶。
    pub is_top: bool,
    /// 发布 IP。
    pub client_ip: Option<String>,
    /// IP 归属地。
    pub ip_location: Option<String>,
    /// 客户端 User-Agent。
    pub user_agent: Option<String>,
    /// Unix 秒创建时间。
    pub create_time: i64,
    /// Unix 秒更新时间。
    pub update_time: Option<i64>,
}

#[derive(Clone, Debug, Serialize)]
/// 评论的目标类型及目标主键。
pub enum CommentTarget {
    /// 图书评论，携带图书主键。
    Book(i64),
    /// 文章评论，携带文章主键。
    Article(i64),
}
