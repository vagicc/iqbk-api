//! 图书章节及章节正文的数据查询。
//!
//! 章节目录和章节正文分表存放：目录只查 `book_chapters`，
//! 阅读页才去 `book_chapters_content` 取正文。

use std::collections::HashMap;

use sea_orm::{ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, QueryOrder, QuerySelect};

use crate::{
    entities::{book_chapters, book_chapters_content},
    error::ApiError,
    models::BookChapter,
};

/// 单本书一次最多返回的章节数。
const MAX_CHAPTERS_PER_BOOK: u64 = 2000;

/// 不指定书籍时（启动聚合数据）一次最多返回的章节数。
const MAX_CHAPTERS: u64 = 5000;

/// 查询章节列表或详情。
///
/// `with_content` 为 `true` 时额外读取章节正文；目录接口应传 `false`，
/// 以避免不必要地传输长文本。
pub async fn find(
    db: &DatabaseConnection,
    book_id: Option<i32>,
    chapter_id: Option<i32>,
    with_content: bool,
) -> Result<Vec<BookChapter>, ApiError> {
    let mut query = book_chapters::Entity::find()
        .filter(book_chapters::Column::Publish.eq(true))
        .order_by_asc(book_chapters::Column::BookId)
        .order_by_asc(book_chapters::Column::Id);
    if let Some(book_id) = book_id {
        query = query
            .filter(book_chapters::Column::BookId.eq(book_id))
            .limit(MAX_CHAPTERS_PER_BOOK);
    } else if let Some(chapter_id) = chapter_id {
        query = query
            .filter(book_chapters::Column::Id.eq(chapter_id))
            .limit(1);
    } else {
        // 没有筛选条件时返回全站目录，必须设一个上限。
        query = query.limit(MAX_CHAPTERS);
    }
    let rows = query.all(db).await?;

    let contents = if with_content && !rows.is_empty() {
        let ids = rows.iter().map(|row| row.id).collect::<Vec<_>>();
        book_chapters_content::Entity::find()
            .filter(book_chapters_content::Column::ChapterId.is_in(ids))
            .all(db)
            .await?
            .into_iter()
            .map(|row| (row.chapter_id, row.content))
            .collect::<HashMap<_, _>>()
    } else {
        HashMap::new()
    };

    Ok(rows
        .into_iter()
        .map(|row| BookChapter {
            id: row.id,
            book_id: row.book_id,
            book_name: row.book_name,
            author: row.author,
            title: row.title,
            content: if with_content {
                contents.get(&row.id).cloned().unwrap_or_default()
            } else {
                String::new()
            },
            visit: row.visit,
            previous: row.previous,
            next: row.next,
            publish: row.publish.unwrap_or(false),
            create_id: row.create_id,
            create: row.create.unwrap_or(0),
            last_time: row
                .last_time
                .map(|time| time.and_utc().timestamp())
                .unwrap_or(0),
        })
        .collect())
}
