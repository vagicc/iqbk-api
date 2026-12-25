//! API URL 查询参数 DTO。

/// 全文搜索接口的查询参数。
#[derive(serde::Deserialize)]
pub struct SearchQuery {
    /// 用户输入的搜索关键词。
    pub q: String,
}

/// 评论筛选参数。
///
/// `target_type` 和 `target_id` 必须同时出现；类型只接受 `book` 或 `article`。
#[derive(serde::Deserialize)]
pub struct CommentQuery {
    /// 评论目标类型：`book` 或 `article`。
    pub target_type: Option<String>,
    /// 评论目标在对应表中的主键。
    pub target_id: Option<i64>,
}
