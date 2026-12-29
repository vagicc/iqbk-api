//! 不对应单张表的聚合与搜索响应 DTO。
//!
//! 这些结构体用于把多张表的结果组合成一个响应，
//! 例如首页聚合数据 [`Bootstrap`] 和跨表搜索 [`SearchOutcome`]。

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

/// 书籍分页响应。
#[derive(Clone, Debug, Serialize)]
pub struct BookPage {
    /// 当前页书籍。
    pub items: Vec<Book>,
    /// 当前筛选条件下的总书籍数。
    pub total: u64,
    /// 当前页码（从 1 开始）。
    pub page: u64,
    /// 每页条数。
    pub page_size: u64,
}

/// 前端启动时取得的聚合数据；书籍只包含请求页，`book_count` 为全部书籍总数。
///
/// `usize` 在 64 位平台上和 `u64` 等宽，但在 32 位平台上是 32 位；
/// 接口里明确使用 `u64`，可以减少跨平台差异。
#[derive(Serialize)]
pub struct Bootstrap {
    /// 图书列表。
    pub books: Vec<Book>,
    /// 当前筛选条件下的图书总数。
    pub book_count: u64,
    /// 章节目录。
    pub chapters: Vec<BookChapter>,
    /// 文章列表。
    pub articles: Vec<Article>,
    /// 最近评论。
    pub comments: Vec<Comment>,
    /// 图书分类。
    pub book_categories: Vec<String>,
    /// 文章分类。
    pub article_categories: Vec<String>,
}
