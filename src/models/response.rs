//! 不对应单张表的聚合与搜索响应 DTO。

use serde::Serialize;

use super::{Article, Book, BookChapter, Comment};

#[derive(Clone, Debug, Serialize)]
pub struct SearchResult {
    pub kind: String,
    pub id: i32,
    pub title: String,
    pub summary: String,
    pub category: Option<String>,
    pub author: Option<String>,
    pub matched_text: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct SearchOutcome {
    pub items: Vec<SearchResult>,
    pub book_count: usize,
    pub article_count: usize,
}

#[derive(Serialize)]
pub struct Bootstrap {
    pub books: Vec<Book>,
    pub chapters: Vec<BookChapter>,
    pub articles: Vec<Article>,
    pub comments: Vec<Comment>,
    pub book_categories: Vec<String>,
    pub article_categories: Vec<String>,
}
