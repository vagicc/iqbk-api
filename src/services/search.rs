//! 图书和文章的跨表关键词搜索。

use std::collections::{HashMap, HashSet};

use sea_orm::{
    ColumnTrait, Condition, DatabaseConnection, EntityTrait, QueryFilter, QueryOrder,
};

use crate::{
    entities::{article, article_content, books},
    error::ApiError,
    models::{SearchOutcome, SearchResult},
};

/// 根据关键词搜索图书及文章。
///
/// 同一个模式会用于图书的多个文本列、文章元数据，以及文章正文表。
pub async fn find(db: &DatabaseConnection, term: &str) -> Result<SearchOutcome, ApiError> {
    let pattern = format!("%{}%", term.replace('%', "\\%").replace('_', "\\_"));

    let book_rows = books::Entity::find()
        .filter(
            Condition::any()
                .add(books::Column::Name.ilike(pattern.clone()))
                .add(books::Column::Author.ilike(pattern.clone()))
                .add(books::Column::Description.ilike(pattern.clone()))
                .add(books::Column::Category.ilike(pattern.clone())),
        )
        .order_by_asc(books::Column::Id)
        .all(db)
        .await?;

    let mut items = Vec::new();
    for row in book_rows {
        items.push(SearchResult {
            kind: "book".to_string(),
            id: row.id,
            title: row.name,
            summary: row.description.clone().unwrap_or_default(),
            category: row.category.clone(),
            author: row.author,
            matched_text: row.category.unwrap_or_default(),
        });
    }

    let mut article_rows = article::Entity::find()
        .filter(article::Column::Available.eq(0))
        .filter(
            Condition::any()
                .add(article::Column::Title.ilike(pattern.clone()))
                .add(article::Column::Summary.ilike(pattern.clone()))
                .add(article::Column::Category.ilike(pattern.clone())),
        )
        .order_by_desc(article::Column::Create)
        .order_by_desc(article::Column::Id)
        .all(db)
        .await?;

    let content_matches = article_content::Entity::find()
        .filter(article_content::Column::Content.ilike(pattern))
        .all(db)
        .await?;
    if !content_matches.is_empty() {
        let content_ids = content_matches.iter().map(|row| row.article_id).collect::<Vec<_>>();
        let mut content_articles = article::Entity::find()
            .filter(article::Column::Available.eq(0))
            .filter(article::Column::Id.is_in(content_ids))
            .order_by_desc(article::Column::Create)
            .order_by_desc(article::Column::Id)
            .all(db)
            .await?;
        let mut seen = article_rows.iter().map(|row| row.id).collect::<HashSet<_>>();
        for row in content_articles.drain(..) {
            if seen.insert(row.id) {
                article_rows.push(row);
            }
        }
    }
    article_rows.sort_by(|a, b| b.create.cmp(&a.create).then_with(|| b.id.cmp(&a.id)));

    let content_ids = article_rows.iter().map(|row| row.id).collect::<Vec<_>>();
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

    for row in article_rows {
        let content = contents.get(&row.id).cloned();
        items.push(SearchResult {
            kind: "article".to_string(),
            id: row.id,
            title: row.title,
            summary: row.summary
                .or_else(|| content.as_ref().map(|text| text.chars().take(80).collect()))
                .unwrap_or_default(),
            category: row.category.clone(),
            author: row.username,
            matched_text: row.category.unwrap_or_default(),
        });
    }

    let book_count = items.iter().filter(|item| item.kind == "book").count();
    let article_count = items.len() - book_count;
    Ok(SearchOutcome { items, book_count, article_count })
}
