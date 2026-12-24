//! 目录和内容读取服务。
//!
//! 本服务使用 SeaORM 实体查询读取数据，并将数据库模型转换为 API DTO。

use std::collections::HashMap;

use rust_decimal::prelude::ToPrimitive;
use sea_orm::{
    ColumnTrait, Condition, DatabaseConnection, EntityTrait, QueryFilter, QueryOrder,
};

use crate::{
    entities::{
        article as article_entity, article_category, article_content as article_content_entity,
        book_chapters as chapter_entity,
        book_chapters_content as chapter_content_entity, book_category, books as books_entity,
        comment as comment_entity,
    },
    error::ApiError,
    models::{
        Article, Book, BookChapter, Bootstrap, Comment, CommentQuery, CommentTarget, SearchOutcome,
        SearchResult,
    },
};

pub async fn bootstrap(db: &DatabaseConnection) -> Result<Bootstrap, ApiError> {
    Ok(Bootstrap {
        books: find_books(db, None).await?,
        chapters: find_chapters(db, None, None, false).await?,
        articles: find_articles(db, None, false).await?,
        comments: find_comments(
            db,
            &CommentQuery {
                target_type: None,
                target_id: None,
            },
        )
        .await?,
        book_categories: find_categories(db, true).await?,
        article_categories: find_categories(db, false).await?,
    })
}

pub async fn find_books(db: &DatabaseConnection, id: Option<i32>) -> Result<Vec<Book>, ApiError> {
    let mut query = books_entity::Entity::find().order_by_desc(books_entity::Column::Id);
    if let Some(id) = id {
        query = query.filter(books_entity::Column::Id.eq(id));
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
        })
        .collect())
}

pub async fn find_chapters(
    db: &DatabaseConnection,
    book_id: Option<i32>,
    chapter_id: Option<i32>,
    with_content: bool,
) -> Result<Vec<BookChapter>, ApiError> {
    let mut query = chapter_entity::Entity::find()
        .filter(chapter_entity::Column::Publish.eq(true))
        .order_by_asc(chapter_entity::Column::BookId)
        .order_by_asc(chapter_entity::Column::Id);
    if let Some(book_id) = book_id {
        query = query.filter(chapter_entity::Column::BookId.eq(book_id));
    } else if let Some(chapter_id) = chapter_id {
        query = query.filter(chapter_entity::Column::Id.eq(chapter_id));
    }
    let rows = query.all(db).await?;

    let contents = if with_content && !rows.is_empty() {
        let ids = rows.iter().map(|row| row.id).collect::<Vec<_>>();
        chapter_content_entity::Entity::find()
            .filter(chapter_content_entity::Column::ChapterId.is_in(ids))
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
            last_time: row.last_time.map(|time| time.and_utc().timestamp()).unwrap_or(0),
        })
        .collect())
}

pub async fn find_articles(
    db: &DatabaseConnection,
    id: Option<i32>,
    with_content: bool,
) -> Result<Vec<Article>, ApiError> {
    let mut query = article_entity::Entity::find()
        .filter(article_entity::Column::Available.eq(0))
        .order_by_desc(article_entity::Column::Create)
        .order_by_desc(article_entity::Column::Id);
    if let Some(id) = id {
        query = query.filter(article_entity::Column::Id.eq(id));
    }
    let rows = query.all(db).await?;

    let contents = if !rows.is_empty() {
        let ids = rows.iter().map(|row| row.id).collect::<Vec<_>>();
        article_content_entity::Entity::find()
            .filter(article_content_entity::Column::ArticleId.is_in(ids))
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
            }
        })
        .collect())
}

pub async fn find_categories(
    db: &DatabaseConnection,
    is_book: bool,
) -> Result<Vec<String>, ApiError> {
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

pub async fn find_comments(
    db: &DatabaseConnection,
    query: &CommentQuery,
) -> Result<Vec<Comment>, ApiError> {
    if query.target_type.is_some() != query.target_id.is_some() {
        return Err(ApiError::BadRequest(
            "target_type and target_id must be provided together",
        ));
    }

    let mut select = comment_entity::Entity::find()
        .order_by_desc(comment_entity::Column::CreateTime)
        .order_by_desc(comment_entity::Column::Id);
    if let Some(target_type) = query.target_type.as_deref() {
        let (target_type_value, target_id) = match (target_type, query.target_id) {
            ("book", Some(target_id)) => (1_i16, target_id),
            ("article", Some(target_id)) => (2_i16, target_id),
            ("book" | "article", None) => {
                return Err(ApiError::BadRequest(
                    "target_type and target_id must be provided together",
                ));
            }
            (_, _) => return Err(ApiError::BadRequest("target_type must be book or article")),
        };
        select = select
            .filter(comment_entity::Column::TargetType.eq(target_type_value))
            .filter(comment_entity::Column::TargetId.eq(target_id));
    } else if query.target_id.is_some() {
        return Err(ApiError::BadRequest(
            "target_type and target_id must be provided together",
        ));
    }

    let rows = select.all(db).await?;
    rows.into_iter()
        .map(|row| {
            let target = match row.target_type {
                1 => CommentTarget::Book(row.target_id),
                2 => CommentTarget::Article(row.target_id),
                _ => {
                    return Err(ApiError::Database(sea_orm::DbErr::Custom(
                        "invalid comment target type".into(),
                    )));
                }
            };
            Ok(Comment {
                id: row.id,
                target,
                author: if row.username.is_empty() {
                    "匿名".to_string()
                } else {
                    row.username
                },
                content: row.content,
                create_time: row.create_time.and_utc().timestamp(),
            })
        })
        .collect()
}

pub async fn search(db: &DatabaseConnection, term: &str) -> Result<SearchOutcome, ApiError> {
    let pattern = format!("%{}%", term.replace('%', "\\%").replace('_', "\\_"));

    let book_rows = books_entity::Entity::find()
        .filter(
            Condition::any()
                .add(books_entity::Column::Name.ilike(pattern.clone()))
                .add(books_entity::Column::Author.ilike(pattern.clone()))
                .add(books_entity::Column::Description.ilike(pattern.clone()))
                .add(books_entity::Column::Category.ilike(pattern.clone())),
        )
        .order_by_asc(books_entity::Column::Id)
        .all(db)
        .await?;

    let mut items = Vec::new();
    for row in book_rows {
        items.push(SearchResult {
            kind: "book".to_string(),
            id: row.id,
            title: row.name,
            summary: row.description.unwrap_or_default(),
            matched_text: row.category.clone().unwrap_or_default(),
            category: row.category,
            author: row.author,
        });
    }

    let article_query = article_entity::Entity::find()
        .filter(article_entity::Column::Available.eq(0))
        .filter(
            Condition::any()
                .add(article_entity::Column::Title.ilike(pattern.clone()))
                .add(article_entity::Column::Summary.ilike(pattern.clone()))
                .add(article_entity::Column::Category.ilike(pattern.clone())),
        )
        .order_by_desc(article_entity::Column::Create)
        .order_by_desc(article_entity::Column::Id);
    let mut article_rows = article_query.all(db).await?;

    let content_matches = article_content_entity::Entity::find()
        .filter(article_content_entity::Column::Content.ilike(pattern))
        .all(db)
        .await?;
    if !content_matches.is_empty() {
        let content_ids = content_matches
            .iter()
            .map(|row| row.article_id)
            .collect::<Vec<_>>();
        let mut content_articles = article_entity::Entity::find()
            .filter(article_entity::Column::Available.eq(0))
            .filter(article_entity::Column::Id.is_in(content_ids))
            .order_by_desc(article_entity::Column::Create)
            .order_by_desc(article_entity::Column::Id)
            .all(db)
            .await?;
        let mut seen = article_rows.iter().map(|row| row.id).collect::<std::collections::HashSet<_>>();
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
        article_content_entity::Entity::find()
            .filter(article_content_entity::Column::ArticleId.is_in(content_ids))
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
    Ok(SearchOutcome {
        items,
        book_count,
        article_count,
    })
}
