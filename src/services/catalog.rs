//! 目录和内容读取服务。
//!
//! 本服务使用参数化 SQL 做内容表的多表投影，并将数据库行转换为 API DTO。
//! 数据库表结构的标准模型定义在 `entities`，API DTO 定义在 `models`。

use sea_orm::{
    ColumnTrait, ConnectionTrait, DatabaseConnection, DbBackend, DbErr, EntityTrait, QueryFilter,
    QueryOrder, QueryResult, Statement,
};

use crate::{
    entities::{article_category, book_category},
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
    let sql = format!(
        "SELECT id, name, author, publisher, front_cover, price::numeric::float8 AS price, \
         category_id, category, description, finish, collect, seo_title, seo_keywords, \
         seo_description, create_id, EXTRACT(EPOCH FROM create_time)::bigint AS create_time \
         FROM books {} ORDER BY id DESC",
        if id.is_some() { "WHERE id = $1" } else { "" }
    );
    let statement = if let Some(id) = id {
        Statement::from_sql_and_values(DbBackend::Postgres, sql, [id.into()])
    } else {
        Statement::from_string(DbBackend::Postgres, sql)
    };
    db.query_all_raw(statement)
        .await?
        .into_iter()
        .map(book_from_row)
        .collect()
}

fn book_from_row(row: QueryResult) -> Result<Book, ApiError> {
    Ok(Book {
        id: row.try_get("", "id")?,
        name: row.try_get("", "name")?,
        author: row.try_get("", "author")?,
        publisher: row.try_get("", "publisher")?,
        front_cover: row.try_get("", "front_cover")?,
        price: row.try_get("", "price")?,
        category_id: row.try_get("", "category_id")?,
        category: row.try_get("", "category")?,
        description: row.try_get("", "description")?,
        finish: row.try_get("", "finish")?,
        collect: row.try_get("", "collect")?,
        seo_title: row.try_get("", "seo_title")?,
        seo_keywords: row.try_get("", "seo_keywords")?,
        seo_description: row.try_get("", "seo_description")?,
        create_id: row.try_get("", "create_id")?,
        create_time: row.try_get("", "create_time")?,
    })
}

pub async fn find_chapters(
    db: &DatabaseConnection,
    book_id: Option<i32>,
    chapter_id: Option<i32>,
    with_content: bool,
) -> Result<Vec<BookChapter>, ApiError> {
    let content_select = if with_content {
        "COALESCE(c.content, '')"
    } else {
        "''"
    };
    let sql = format!(
        "SELECT ch.id, ch.book_id, ch.book_name, ch.author, ch.title, {content_select} AS content, \
         ch.visit, ch.previous, ch.next, ch.publish, ch.create_id, COALESCE(ch.create, 0) AS create, \
         EXTRACT(EPOCH FROM ch.last_time)::bigint AS last_time \
         FROM book_chapters ch \
         {} \
         WHERE ch.publish = TRUE {} \
         ORDER BY ch.book_id, ch.id",
        if with_content {
            "LEFT JOIN book_chapters_content c ON c.chapter_id = ch.id"
        } else {
            ""
        },
        if book_id.is_some() {
            "AND ch.book_id = $1"
        } else if chapter_id.is_some() {
            "AND ch.id = $1"
        } else {
            ""
        }
    );
    let filter_id = book_id.or(chapter_id);
    let statement = if let Some(filter_id) = filter_id {
        Statement::from_sql_and_values(DbBackend::Postgres, sql, [filter_id.into()])
    } else {
        Statement::from_string(DbBackend::Postgres, sql)
    };
    db.query_all_raw(statement)
        .await?
        .into_iter()
        .map(chapter_from_row)
        .collect()
}

fn chapter_from_row(row: QueryResult) -> Result<BookChapter, ApiError> {
    Ok(BookChapter {
        id: row.try_get("", "id")?,
        book_id: row.try_get("", "book_id")?,
        book_name: row.try_get("", "book_name")?,
        author: row.try_get("", "author")?,
        title: row.try_get("", "title")?,
        content: row.try_get("", "content")?,
        visit: row.try_get("", "visit")?,
        previous: row.try_get("", "previous")?,
        next: row.try_get("", "next")?,
        publish: row.try_get("", "publish")?,
        create_id: row.try_get("", "create_id")?,
        create: row.try_get("", "create")?,
        last_time: row.try_get("", "last_time")?,
    })
}

pub async fn find_articles(
    db: &DatabaseConnection,
    id: Option<i32>,
    with_content: bool,
) -> Result<Vec<Article>, ApiError> {
    let content_select = if with_content {
        "COALESCE(c.content, '')"
    } else {
        "''"
    };
    let sql = format!(
        "SELECT a.id, a.title, a.cover, \
         COALESCE(a.summary, LEFT(c.content, 240)) AS summary, a.seo_title, a.seo_keywords, \
         a.seo_description, a.category_id, a.category, a.columns_id, a.available, a.nav_id, \
         a.visit, a.collect, a.share, a.user_id, a.username, COALESCE(a.create, 0) AS create, \
         EXTRACT(EPOCH FROM a.last_time)::bigint AS last_time, {content_select} AS content \
         FROM article a LEFT JOIN article_content c ON c.article_id = a.id \
         WHERE a.available = 0 {} \
         ORDER BY a.create DESC NULLS LAST, a.id DESC",
        if id.is_some() { "AND a.id = $1" } else { "" }
    );
    let statement = if let Some(id) = id {
        Statement::from_sql_and_values(DbBackend::Postgres, sql, [id.into()])
    } else {
        Statement::from_string(DbBackend::Postgres, sql)
    };
    db.query_all_raw(statement)
        .await?
        .into_iter()
        .map(article_from_row)
        .collect()
}

fn article_from_row(row: QueryResult) -> Result<Article, ApiError> {
    Ok(Article {
        id: row.try_get("", "id")?,
        title: row.try_get("", "title")?,
        cover: row.try_get("", "cover")?,
        summary: row.try_get("", "summary")?,
        seo_title: row.try_get("", "seo_title")?,
        seo_keywords: row.try_get("", "seo_keywords")?,
        seo_description: row.try_get("", "seo_description")?,
        category_id: row.try_get("", "category_id")?,
        category: row.try_get("", "category")?,
        columns_id: row.try_get("", "columns_id")?,
        available: row.try_get("", "available")?,
        nav_id: row.try_get("", "nav_id")?,
        visit: row.try_get("", "visit")?,
        collect: row.try_get("", "collect")?,
        share: row.try_get("", "share")?,
        user_id: row.try_get("", "user_id")?,
        username: row.try_get("", "username")?,
        create: row.try_get("", "create")?,
        last_time: row.try_get("", "last_time")?,
        content: row.try_get("", "content")?,
    })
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

    let target_filter = match query.target_type.as_deref() {
        Some("book") => "AND c.target_type = 1 AND c.target_id = $1",
        Some("article") => "AND c.target_type = 2 AND c.target_id = $1",
        Some(_) => return Err(ApiError::BadRequest("target_type must be book or article")),
        None => "",
    };
    let sql = format!(
        "SELECT id, target_type, target_id, username, content, \
         EXTRACT(EPOCH FROM create_time)::bigint AS create_time \
         FROM comment c WHERE TRUE {target_filter} ORDER BY create_time DESC, id DESC"
    );
    let statement = if let Some(id) = query.target_id {
        Statement::from_sql_and_values(DbBackend::Postgres, sql, [id.into()])
    } else {
        Statement::from_string(DbBackend::Postgres, sql)
    };
    db.query_all_raw(statement)
        .await?
        .into_iter()
        .map(comment_from_row)
        .collect()
}

fn comment_from_row(row: QueryResult) -> Result<Comment, ApiError> {
    let target_type: i16 = row.try_get("", "target_type")?;
    let target_id: i32 = row.try_get("", "target_id")?;
    let target = match target_type {
        1 => CommentTarget::Book(target_id),
        2 => CommentTarget::Article(target_id),
        _ => {
            return Err(ApiError::Database(DbErr::Custom(
                "invalid comment target type".into(),
            )));
        }
    };
    Ok(Comment {
        id: row.try_get("", "id")?,
        target,
        author: row
            .try_get::<Option<String>>("", "username")?
            .unwrap_or_else(|| "匿名".to_string()),
        content: row.try_get("", "content")?,
        create_time: row.try_get("", "create_time")?,
    })
}

pub async fn search(db: &DatabaseConnection, term: &str) -> Result<SearchOutcome, ApiError> {
    let pattern = format!("%{}%", term.replace('%', "\\%").replace('_', "\\_"));
    let book_rows = db
        .query_all_raw(Statement::from_sql_and_values(
            DbBackend::Postgres,
            "SELECT id, name, author, description, category FROM books \
             WHERE name ILIKE $1 OR author ILIKE $1 OR description ILIKE $1 OR category ILIKE $1 \
             ORDER BY id",
            [pattern.clone().into()],
        ))
        .await?;
    let mut items = Vec::new();
    for row in book_rows {
        let name: String = row.try_get("", "name")?;
        items.push(SearchResult {
            kind: "book".to_string(),
            id: row.try_get("", "id")?,
            title: name,
            summary: row
                .try_get::<Option<String>>("", "description")?
                .unwrap_or_default(),
            category: row.try_get("", "category")?,
            author: row.try_get("", "author")?,
            matched_text: row
                .try_get::<Option<String>>("", "category")?
                .unwrap_or_default(),
        });
    }

    let article_rows = db
        .query_all_raw(Statement::from_sql_and_values(
            DbBackend::Postgres,
            "SELECT a.id, a.title, a.summary, a.category, a.username, c.content \
             FROM article a LEFT JOIN article_content c ON c.article_id = a.id \
             WHERE a.available = 0 AND (a.title ILIKE $1 OR a.summary ILIKE $1 \
               OR c.content ILIKE $1 OR a.category ILIKE $1) \
             ORDER BY a.create DESC NULLS LAST, a.id DESC",
            [pattern.into()],
        ))
        .await?;
    for row in article_rows {
        let title: String = row.try_get("", "title")?;
        let content: Option<String> = row.try_get("", "content")?;
        let summary: Option<String> = row.try_get("", "summary")?;
        let category: Option<String> = row.try_get("", "category")?;
        items.push(SearchResult {
            kind: "article".to_string(),
            id: row.try_get("", "id")?,
            title,
            summary: summary
                .or(content.map(|text| text.chars().take(80).collect()))
                .unwrap_or_default(),
            category: category.clone(),
            author: row.try_get("", "username")?,
            matched_text: category.unwrap_or_default(),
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
