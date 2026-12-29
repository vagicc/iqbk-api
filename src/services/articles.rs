//! 文章及文章正文的数据查询。
//!
//! 文章元数据在 `article` 表，正文在 `article_content` 表。
//! 列表接口只返回摘要类字段，详情接口才读取正文，避免一次传输大量长文本。

use std::collections::HashMap;

use sea_orm::{ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, QueryOrder, QuerySelect};

use crate::{
    entities::{article, article_content},
    error::ApiError,
    models::Article,
};

/// 单次列表查询最多返回的文章数。
///
/// 文章数量会随运营时间增长，没有上限的全表查询迟早会拖慢接口。
const MAX_ARTICLE_ROWS: u64 = 200;

/// 查询文章列表或详情。
///
/// * `id`：`Some` 时只查这一篇，`None` 时查列表；
/// * `with_content`：列表接口传 `false`，详情接口传 `true`。
///
/// 列表仍需要摘要：如果数据库里的 `summary` 为空，会用正文前 240 字补一个。
/// 因此只有“缺摘要”的那些文章才需要额外读取正文，而不是全部读取。
pub async fn find(
    db: &DatabaseConnection,
    id: Option<i32>,
    with_content: bool,
) -> Result<Vec<Article>, ApiError> {
    let mut query = article::Entity::find()
        .filter(article::Column::Available.eq(0))
        .order_by_desc(article::Column::Create)
        .order_by_desc(article::Column::Id)
        .limit(MAX_ARTICLE_ROWS);
    if let Some(id) = id {
        query = query.filter(article::Column::Id.eq(id));
    }
    let rows = query.all(db).await?;

    // 只取“确实需要正文”的文章 ID：
    // 详情接口需要全文；列表接口只在摘要为空时需要正文来生成摘要。
    let content_ids: Vec<i32> = rows
        .iter()
        .filter(|row| with_content || row.summary.is_none())
        .map(|row| row.id)
        .collect();

    let contents = if content_ids.is_empty() {
        HashMap::new()
    } else {
        article_content::Entity::find()
            .filter(article_content::Column::ArticleId.is_in(content_ids))
            .all(db)
            .await?
            .into_iter()
            .map(|row| (row.article_id, row.content))
            .collect::<HashMap<_, _>>()
    };

    Ok(rows
        .into_iter()
        .map(|row| {
            let content = contents.get(&row.id).cloned().unwrap_or_default();
            let summary = row.summary.clone().or_else(|| {
                if content.is_empty() {
                    None
                } else {
                    Some(content.chars().take(240).collect())
                }
            });
            Article {
                id: row.id,
                title: row.title,
                cover: row.cover,
                summary,
                seo_title: row.seo_title,
                seo_keywords: row.seo_keywords,
                seo_description: row.seo_description,
                category_id: row.category_id,
                category: row.category,
                columns_id: row.columns_id,
                available: row.available.unwrap_or(0),
                nav_id: row.nav_id,
                visit: row.visit,
                collect: row.collect,
                share: row.share,
                user_id: row.user_id,
                username: row.username,
                create: row.create.unwrap_or(0),
                last_time: row
                    .last_time
                    .map(|time| time.and_utc().timestamp())
                    .unwrap_or(0),
                // 列表接口不返回正文，即使内部读取过也在这里丢弃。
                content: if with_content { content } else { String::new() },
                comment_count: row.comment_count,
            }
        })
        .collect())
}
