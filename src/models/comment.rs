//! `comments` 表对应的 API DTO、发布请求和评论目标类型。
//!
//! # 评论的数据结构
//!
//! 数据库里评论用 `target_type`（1=书、2=文章）+ `target_id` 表示目标。
//! 对外 JSON 则转换成更直观的枚举：
//!
//! ```json
//! { "target": { "Book": 37 } }
//! ```
//!
//! # 给 Rust 新手
//!
//! * `enum` 的变体可以携带数据（`Book(i64)` 里的 `i64` 就是书籍 ID）；
//! * serde 默认把带数据的枚举序列化成 `{"变体名": 数据}`；
//! * `#[serde(skip_serializing)]` 表示字段存在、但不输出到 JSON，
//!   适合 `client_ip` 这类只给后台审计用的信息。

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize)]
/// 评论列表接口使用的 DTO。
pub struct Comment {
    /// 评论主键。
    pub id: i64,
    /// 评论所属目标。
    pub target: CommentTarget,
    /// 顶层评论主键。
    pub root_id: Option<i64>,
    /// 直接父评论主键。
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
    /// 发布 IP；仅后台审计使用，不向公开接口输出。
    #[serde(skip_serializing)]
    pub client_ip: Option<String>,
    /// IP 归属地。
    pub ip_location: Option<String>,
    /// 客户端 User-Agent；仅后台审计使用，不向公开接口输出。
    #[serde(skip_serializing)]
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

#[derive(Clone, Debug, Deserialize)]
/// 发表评论或回复评论的请求体。
pub struct CreateCommentRequest {
    /// 目标类型：`book` 或 `article`。
    pub target_type: String,
    /// 目标在对应表中的主键。
    pub target_id: i64,
    /// 评论正文，最多 1000 字。
    pub content: String,
    /// 书籍评分 1~5；文章评论必须为空。
    #[serde(default)]
    pub rating: Option<i16>,
    /// 被回复的评论主键；为空表示发表顶层评论。
    #[serde(default)]
    pub parent_id: Option<i64>,
}
