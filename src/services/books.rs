//! 图书表的数据查询与数据库模型到 API DTO 的转换。

use rust_decimal::prelude::ToPrimitive;
use sea_orm::{ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, QueryOrder};

use crate::{entities::books, error::ApiError, models::Book};

/// 查询全部图书或按 ID 查询单本图书。
///
/// `id` 为 `None` 时返回全部数据；为 `Some` 时只筛选对应主键。
pub async fn find(db: &DatabaseConnection, id: Option<i32>) -> Result<Vec<Book>, ApiError> {
    let mut query = books::Entity::find().order_by_desc(books::Column::Id);
    if let Some(id) = id {
        query = query.filter(books::Column::Id.eq(id));
    }
    Ok(query
        .all(db)
        .await?
        .into_iter()
        .map(|row| Book {
            id: row.id,
            name: row.name,
            author: row.author,
            publisher: row.publisher,
            front_cover: row.front_cover,
            price: row.price.and_then(|price| price.to_f64()).unwrap_or(0.0),
            category_id: row.category_id,
            category: row.category,
            description: row.description,
            finish: row.finish.unwrap_or(false),
            collect: row.collect.unwrap_or(0),
            seo_title: row.seo_title,
            seo_keywords: row.seo_keywords,
            seo_description: row.seo_description,
            create_id: row.create_id,
            create_time: row.create_time.map(|time| time.and_utc().timestamp()).unwrap_or(0),
            comment_count: row.comment_count,
        })
        .collect())
}
