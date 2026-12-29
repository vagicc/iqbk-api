//! 首页/启动聚合数据服务。
//!
//! 前端启动时如果分别请求书籍、章节、文章、评论、分类，会产生 5 次网络往返。
//! 这里把它们合并到一个响应里，代价是服务端要串行执行几次查询。
//!
//! 每一项都使用了有上限的查询：
//! * 书籍：调用方传入分页结果；
//! * 章节：见 `chapters::find` 的上限；
//! * 文章：最多 200 条；
//! * 评论：最近 50 条。

use sea_orm::DatabaseConnection;

use crate::{
    error::ApiError,
    models::{BookPage, Bootstrap, CommentQuery},
    services::{articles, categories, chapters, comments},
};

/// 汇总前端启动时需要的数据，图书列表使用控制器查询好的第一页。
pub async fn find(db: &DatabaseConnection, book_page: BookPage) -> Result<Bootstrap, ApiError> {
    Ok(Bootstrap {
        books: book_page.items,
        book_count: book_page.total,
        chapters: chapters::find(db, None, None, false).await?,
        articles: articles::find(db, None, false).await?,
        comments: comments::find(
            db,
            &CommentQuery {
                target_type: None,
                target_id: None,
                // 启动数据只带最近的评论，避免首页一次下载整张评论表。
                limit: Some(50),
            },
        )
        .await?,
        book_categories: categories::find(db, true).await?,
        article_categories: categories::find(db, false).await?,
    })
}
