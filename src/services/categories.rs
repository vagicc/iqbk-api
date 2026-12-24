//! 图书分类和文章分类查询。

use sea_orm::{ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, QueryOrder};

use crate::{entities::{article_category, book_category}, error::ApiError};

/// 查询分类名称。
///
/// `is_book` 为 `true` 查询图书分类，否则查询文章分类。
pub async fn find(db: &DatabaseConnection, is_book: bool) -> Result<Vec<String>, ApiError> {
    if is_book {
        let rows = book_category::Entity::find()
            .filter(book_category::Column::Show.eq(true))
            .order_by_asc(book_category::Column::OrderBy)
            .order_by_asc(book_category::Column::Id)
            .all(db)
            .await?;
        Ok(rows.into_iter().map(|row| row.category).collect())
    } else {
        let rows = article_category::Entity::find()
            .filter(article_category::Column::Show.ne(0))
            .order_by_asc(article_category::Column::OrderBy)
            .order_by_asc(article_category::Column::Id)
            .all(db)
            .await?;
        Ok(rows.into_iter().map(|row| row.category).collect())
    }
}
