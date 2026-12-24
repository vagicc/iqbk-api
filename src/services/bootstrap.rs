//! 首页/启动聚合数据服务。

use sea_orm::DatabaseConnection;

use crate::{
    error::ApiError,
    models::{Bootstrap, CommentQuery},
    services::{articles, books, categories, chapters, comments},
};

/// 汇总前端启动时需要的图书、章节、文章、评论和分类数据。
pub async fn find(db: &DatabaseConnection) -> Result<Bootstrap, ApiError> {
    Ok(Bootstrap {
        books: books::find(db, None).await?,
        chapters: chapters::find(db, None, None, false).await?,
        articles: articles::find(db, None, false).await?,
        comments: comments::find(
            db,
            &CommentQuery { target_type: None, target_id: None },
        )
        .await?,
        book_categories: categories::find(db, true).await?,
        article_categories: categories::find(db, false).await?,
    })
}
