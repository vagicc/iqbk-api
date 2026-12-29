//! 图书分类和文章分类查询。
//!
//! 两张分类表结构相似，所以用一个 `is_book: bool` 参数区分。
//! 这种“用布尔值选择分支”的写法适合两个分支都很短的场景；
//! 如果分支变多，更适合拆成两个函数或使用枚举。

use sea_orm::{ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, QueryOrder};

use crate::{
    entities::{article_category, book_category},
    error::ApiError,
};

/// 查询分类名称。
///
/// `is_book` 为 `true` 查询图书分类，否则查询文章分类。
/// 只返回“展示开关打开”的分类，并按排序值升序排列。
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
