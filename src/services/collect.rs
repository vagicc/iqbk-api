//! 用户收藏的增删、状态查询和 keyset 列表。
//!
//! # 为什么收藏和计数要放在一条 SQL 里
//!
//! “插入收藏记录”和“把内容的收藏数 +1”必须同时成功或同时失败，
//! 否则会出现“收藏成功但计数没变”的脏数据。
//! 这里用 PostgreSQL 的 `WITH ... UPDATE ... FROM` 把两件事合并成一条语句，
//! 由数据库保证原子性，比在 Rust 里开事务更短、更快。
//!
//! # 给 Rust 新手
//!
//! * `FromQueryResult` 让自定义结构体可以直接接收原生 SQL 的查询结果；
//! * `Statement::from_sql_and_values` 用 `$1`、`$2` 占位符传参，
//!   参数值由数据库驱动转义，**不要**用字符串拼接 SQL（会引入注入风险）；
//! * `match` 用来穷举 `target_type` 的取值，`_ =>` 处理其余非法值。

use chrono::{DateTime, FixedOffset};
use sea_orm::{ColumnTrait, QueryFilter};
use sea_orm::{
    ConnectionTrait, DatabaseConnection, DbBackend, EntityTrait, FromQueryResult, PaginatorTrait,
    Statement,
};

use crate::{
    entities::{article, books, collect},
    error::ApiError,
    models::{
        CollectItem, CollectListQuery, CollectPage, CollectRequest, CollectStatus,
        CollectStatusQuery,
    },
};

const DEFAULT_PAGE_SIZE: u64 = 20;
const MAX_PAGE_SIZE: u64 = 50;

#[derive(FromQueryResult)]
struct CollectRow {
    id: i64,
    target_type: i16,
    target_id: i64,
    title: String,
    category: Option<String>,
    author: Option<String>,
    create_time: DateTime<FixedOffset>,
}

fn validate_target(target_type: i16, target_id: i64) -> Result<(), ApiError> {
    if !matches!(target_type, 1 | 2) {
        return Err(ApiError::BadRequest("target_type must be 1 or 2"));
    }
    if target_id <= 0 {
        return Err(ApiError::BadRequest("target_id must be positive"));
    }
    Ok(())
}

async fn ensure_target_exists(
    db: &DatabaseConnection,
    target_type: i16,
    target_id: i64,
) -> Result<(), ApiError> {
    validate_target(target_type, target_id)?;
    let id =
        i32::try_from(target_id).map_err(|_| ApiError::BadRequest("target_id is out of range"))?;
    let exists = match target_type {
        1 => books::Entity::find_by_id(id).one(db).await?.is_some(),
        2 => article::Entity::find_by_id(id)
            .filter(article::Column::Available.eq(0))
            .one(db)
            .await?
            .is_some(),
        _ => false,
    };
    if !exists {
        return Err(ApiError::NotFound("collect target not found"));
    }
    Ok(())
}

/// 返回当前用户对指定内容的收藏状态和该内容的收藏总数。
pub async fn status(
    db: &DatabaseConnection,
    user_id: i32,
    query: &CollectStatusQuery,
) -> Result<CollectStatus, ApiError> {
    ensure_target_exists(db, query.target_type, query.target_id).await?;
    let matching = collect::Entity::find()
        .filter(collect::Column::UserId.eq(user_id))
        .filter(collect::Column::TargetType.eq(query.target_type))
        .filter(collect::Column::TargetId.eq(query.target_id));
    let collected = matching.clone().one(db).await?.is_some();
    let count = collect::Entity::find()
        .filter(collect::Column::TargetType.eq(query.target_type))
        .filter(collect::Column::TargetId.eq(query.target_id))
        .count(db)
        .await?;
    Ok(CollectStatus { collected, count })
}

/// 添加收藏。唯一索引保证并发请求也不会产生重复收藏。
pub async fn create(
    db: &DatabaseConnection,
    user_id: i32,
    request: &CollectRequest,
) -> Result<CollectStatus, ApiError> {
    ensure_target_exists(db, request.target_type, request.target_id).await?;
    let sql = match request.target_type {
        1 => {
            "WITH inserted AS ( \
                 INSERT INTO collect (user_id, target_type, target_id) \
                 VALUES ($1, $2, $3) \
                 ON CONFLICT (user_id, target_type, target_id) DO NOTHING \
                 RETURNING user_id, target_id \
             ), content_count AS ( \
                 UPDATE books SET collect = collect + 1 \
                 FROM inserted WHERE books.id = inserted.target_id \
             ) \
             UPDATE users SET collect_count = collect_count + 1 \
             FROM inserted WHERE users.id = inserted.user_id"
        }
        2 => {
            "WITH inserted AS ( \
                 INSERT INTO collect (user_id, target_type, target_id) \
                 VALUES ($1, $2, $3) \
                 ON CONFLICT (user_id, target_type, target_id) DO NOTHING \
                 RETURNING user_id, target_id \
             ), content_count AS ( \
                 UPDATE article SET collect = collect + 1 \
                 FROM inserted WHERE article.id = inserted.target_id \
             ) \
             UPDATE users SET collect_count = collect_count + 1 \
             FROM inserted WHERE users.id = inserted.user_id"
        }
        _ => return Err(ApiError::BadRequest("target_type must be 1 or 2")),
    };
    let statement = Statement::from_sql_and_values(
        DbBackend::Postgres,
        sql,
        [
            user_id.into(),
            request.target_type.into(),
            request.target_id.into(),
        ],
    );
    db.execute_raw(statement).await?;

    status(
        db,
        user_id,
        &CollectStatusQuery {
            target_type: request.target_type,
            target_id: request.target_id,
        },
    )
    .await
}

/// 删除当前用户对指定内容的收藏；重复删除同样成功。
pub async fn delete(
    db: &DatabaseConnection,
    user_id: i32,
    request: &CollectRequest,
) -> Result<CollectStatus, ApiError> {
    validate_target(request.target_type, request.target_id)?;
    let sql = match request.target_type {
        1 => {
            "WITH deleted AS ( \
                 DELETE FROM collect \
                 WHERE user_id = $1 AND target_type = $2 AND target_id = $3 \
                 RETURNING user_id, target_id \
             ), content_count AS ( \
                 UPDATE books SET collect = GREATEST(collect - 1, 0) \
                 FROM deleted WHERE books.id = deleted.target_id \
             ) \
             UPDATE users SET collect_count = GREATEST(collect_count - 1, 0) \
             FROM deleted WHERE users.id = deleted.user_id"
        }
        2 => {
            "WITH deleted AS ( \
                 DELETE FROM collect \
                 WHERE user_id = $1 AND target_type = $2 AND target_id = $3 \
                 RETURNING user_id, target_id \
             ), content_count AS ( \
                 UPDATE article SET collect = GREATEST(collect - 1, 0) \
                 FROM deleted WHERE article.id = deleted.target_id \
             ) \
             UPDATE users SET collect_count = GREATEST(collect_count - 1, 0) \
             FROM deleted WHERE users.id = deleted.user_id"
        }
        _ => return Err(ApiError::BadRequest("target_type must be 1 or 2")),
    };
    let statement = Statement::from_sql_and_values(
        DbBackend::Postgres,
        sql,
        [
            user_id.into(),
            request.target_type.into(),
            request.target_id.into(),
        ],
    );
    db.execute_raw(statement).await?;

    let count = collect::Entity::find()
        .filter(collect::Column::TargetType.eq(request.target_type))
        .filter(collect::Column::TargetId.eq(request.target_id))
        .count(db)
        .await?;
    Ok(CollectStatus {
        collected: false,
        count,
    })
}

/// 通过 `collect.id DESC` 游标读取当前用户收藏，并关联目标标题等展示信息。
pub async fn list(
    db: &DatabaseConnection,
    user_id: i32,
    query: &CollectListQuery,
) -> Result<CollectPage, ApiError> {
    if let Some(target_type) = query.target_type {
        validate_target(target_type, 1)?;
    }
    if query.before_id.is_some_and(|id| id <= 0) {
        return Err(ApiError::BadRequest("before_id must be positive"));
    }

    let limit = query
        .limit
        .unwrap_or(DEFAULT_PAGE_SIZE)
        .clamp(1, MAX_PAGE_SIZE);
    let statement = Statement::from_sql_and_values(
        DbBackend::Postgres,
        "SELECT c.id, c.target_type, c.target_id, \
                COALESCE( \
                    CASE WHEN c.target_type = 1 THEN b.name ELSE a.title END, \
                    CASE WHEN c.target_type = 1 THEN '已删除的书籍' ELSE '已删除的文章' END \
                ) AS title, \
                CASE WHEN c.target_type = 1 THEN b.category ELSE a.category END AS category, \
                CASE WHEN c.target_type = 1 THEN b.author ELSE a.username END AS author, \
                c.create_time \
         FROM collect AS c \
         LEFT JOIN books AS b ON c.target_type = 1 AND b.id = c.target_id \
         LEFT JOIN article AS a \
           ON c.target_type = 2 AND a.id = c.target_id AND a.available = 0 \
         WHERE c.user_id = $1 \
           AND ($2::SMALLINT IS NULL OR c.target_type = $2) \
           AND ($3::BIGINT IS NULL OR c.id < $3) \
         ORDER BY c.id DESC \
         LIMIT $4",
        [
            user_id.into(),
            query.target_type.into(),
            query.before_id.into(),
            (limit + 1).into(),
        ],
    );
    let mut rows = CollectRow::find_by_statement(statement).all(db).await?;
    let has_more = rows.len() > limit as usize;
    rows.truncate(limit as usize);
    let next_cursor = if has_more {
        rows.last().map(|row| row.id)
    } else {
        None
    };
    let items = rows
        .into_iter()
        .map(|row| CollectItem {
            id: row.id,
            target_type: row.target_type,
            target_id: row.target_id,
            title: row.title,
            category: row.category,
            author: row.author,
            create_time: row.create_time.timestamp(),
        })
        .collect();

    Ok(CollectPage {
        items,
        next_cursor,
        has_more,
    })
}

#[cfg(test)]
mod tests {
    use super::validate_target;

    #[test]
    fn validates_favorite_target_type_and_id() {
        assert!(validate_target(1, 7).is_ok());
        assert!(validate_target(2, 9).is_ok());
        assert!(validate_target(0, 7).is_err());
        assert!(validate_target(3, 7).is_err());
        assert!(validate_target(1, 0).is_err());
    }
}
