//! API URL 查询参数 DTO。

#[derive(serde::Deserialize)]
pub struct SearchQuery {
    pub q: String,
}

#[derive(serde::Deserialize)]
pub struct CommentQuery {
    pub target_type: Option<String>,
    pub target_id: Option<i32>,
}
