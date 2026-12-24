//! 不对应单张表的聚合与搜索响应 DTO。

use serde::Serialize;

use super::{Article, Book, BookChapter, Comment};

/// 单条跨表搜索结果。
#[derive(Clone, Debug, Serialize)]
pub struct SearchResult {
    /// 结果来源，如 `book` 或 `article`。
    pub kind: String,
    /// 来源表中的主键。
    pub id: i32,
    /// 显示标题。
    pub title: String,
    /// 摘要文本。
    pub summary: String,
    /// 可选分类。
    pub category: Option<String>,
    /// 可选作者或用户名。
    pub author: Option<String>,
    /// 用于前端展示匹配信息的文本。
    pub matched_text: String,
}

/// 跨表搜索的汇总响应。
#[derive(Clone, Debug, Serialize)]
pub struct SearchOutcome {
    /// 图书和文章的合并结果。
    pub items: Vec<SearchResult>,
    /// 图书结果数量。
    pub book_count: usize,
    /// 文章结果数量。
    pub article_count: usize,
}

/// 前端启动时一次性取得的聚合数据。
#[derive(Serialize)]
pub struct Bootstrap {
    /// 图书列表。
    pub books: Vec<Book>,
    /// 章节目录。
    pub chapters: Vec<BookChapter>,
    /// 文章列表。
    pub articles: Vec<Article>,
    /// 评论列表。
    pub comments: Vec<Comment>,
    /// 图书分类。
    pub book_categories: Vec<String>,
    /// 文章分类。
    pub article_categories: Vec<String>,
}
