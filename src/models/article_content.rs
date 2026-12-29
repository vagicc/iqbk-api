//! `article_content` 表对应的文章正文数据结构。
//!
//! 正文单独成表的好处是：列表查询只扫元数据表，
//! 不会因为表里有大量长文本而变慢。

use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
/// 文章正文及更新时间的数据结构。
pub struct ArticleContent {
    /// 对应文章主键。
    pub article_id: i32,
    /// 完整正文。
    pub content: String,
    /// Unix 秒更新时间。
    pub last_time: Option<i64>,
}
