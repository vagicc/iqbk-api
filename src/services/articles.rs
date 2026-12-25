//! 文章及文章正文的数据查询。

use std::collections::HashMap;

use sea_orm::{ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, QueryOrder};

use crate::{
    entities::{article, article_content},
    error::ApiError,
    models::Article,
};

/// 查询文章列表或详情。
///
/// 列表接口传 `false`，只提供摘要类数据；详情接口传 `true`，
/// 并使用关联的正文表补充正文。
pub async fn find(
    db: &DatabaseConnection,
    id: Option<i32>,
    with_content: bool,
) -> Result<Vec<Article>, ApiError> {
    let mut query = article::Entity::find()
        .filter(article::Column::Available.eq(0))
        .order_by_desc(article::Column::Create)
        .order_by_desc(article::Column::Id);
    if let Some(id) = id {
        query = query.filter(article::Column::Id.eq(id));
    }
    let rows = query.all(db).await?;

    let contents = if !rows.is_empty() {
        let ids = rows.iter().map(|row| row.id).collect::<Vec<_>>();
        article_content::Entity::find()
            .filter(article_content::Column::ArticleId.is_in(ids))
            .all(db)
            .await?
            .into_iter()
            .map(|row| (row.article_id, row.content))
            .collect::<HashMap<_, _>>()
    } else {
        HashMap::new()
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
                last_time: row.last_time.map(|time| time.and_utc().timestamp()).unwrap_or(0),
                content: if with_content { content } else { String::new() },
                comment_count: row.comment_count,
            }
        })
        .collect())
}
