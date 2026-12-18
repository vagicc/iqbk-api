//! `article_content` 表对应的文章正文数据结构。

use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub struct ArticleContent {
    pub article_id: i32,
    pub content: String,
    pub last_time: Option<i64>,
}
