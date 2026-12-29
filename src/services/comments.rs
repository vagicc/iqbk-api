//! 评论查询、发表、回复与软删除。
//!
//! # 数据一致性
//!
//! 发表评论时要同时做三件事：
//! 1. 插入评论；
//! 2. 给书籍/文章的 `comment_count` +1；
//! 3. 给用户的 `comment_count` +1，回复时还要给顶层评论的 `reply_count` +1。
//!
//! 这些操作放在同一个数据库事务里：任意一步失败，全部回滚，
//! 不会出现“评论写入成功但计数没变”的情况。
//!
//! # 关于动态表名
//!
//! 下面的 `format!("UPDATE {} ...", target_table(target_type))` 看起来像拼接 SQL，
//! 但 `target_table` 只会返回 `"books"` 或 `"article"` 两个常量，
//! 用户输入无法进入表名；真正的数据值仍然通过 `$1` 参数传递。
//!
//! # 给 Rust 新手
//!
//! * `TransactionTrait::begin()` 开启事务，`commit()` 提交；
//!   如果 `txn` 在提交前被丢弃，SeaORM 会自动回滚；
//! * `Ok(...)` / `Err(...)` 是 `Result` 的两个变体，`?` 只对 `Err` 提前返回；
//! * `format!` 生成 `String`，`&str` 是借用的字符串切片。

use std::net::IpAddr;

use sea_orm::{
    ActiveModelTrait, ColumnTrait, ConnectionTrait, DatabaseConnection, DbBackend, EntityTrait,
    IntoActiveModel, PaginatorTrait, QueryFilter, QueryOrder, QuerySelect, Set, Statement,
    TransactionTrait,
};

use crate::{
    entities::{article, books, comment},
    error::ApiError,
    models::{AuthUser, Comment, CommentQuery, CommentTarget, CreateCommentRequest},
    rate_limit,
};

/// 评论正文的最大字符数，与数据库 VARCHAR(1000) 保持一致。
const MAX_CONTENT_CHARS: usize = 1000;

/// 单次查询允许返回的最大评论条数。
///
/// 列表接口必须有限制，否则数据量变大后一次请求就会读出整张表。
pub const MAX_COMMENT_LIMIT: u64 = 200;

/// 按具体内容（某本书/某篇文章）查询时的默认条数。
const DEFAULT_TARGET_LIMIT: u64 = 100;

/// 全站评论中心（不指定目标）的默认条数，只展示最近的一批。
const DEFAULT_GLOBAL_LIMIT: u64 = 50;

fn target_type_value(target_type: &str) -> Result<i16, ApiError> {
    match target_type {
        "book" => Ok(1),
        "article" => Ok(2),
        _ => Err(ApiError::BadRequest("target_type must be book or article")),
    }
}

fn target_table(target_type: i16) -> &'static str {
    if target_type == 1 { "books" } else { "article" }
}

fn to_comment(row: comment::Model) -> Comment {
    let target = if row.target_type == 1 {
        CommentTarget::Book(row.target_id)
    } else {
        CommentTarget::Article(row.target_id)
    };
    Comment {
        id: row.id,
        target,
        root_id: row.root_id,
        parent_id: row.parent_id,
        reply_user_id: row.reply_user_id,
        reply_username: row.reply_username,
        user_id: row.user_id,
        author: if row.username.is_empty() {
            "匿名".to_string()
        } else {
            row.username
        },
        content: row.content,
        rating: row.rating,
        like_count: row.like_count,
        reply_count: row.reply_count,
        status: row.status,
        is_top: row.is_top,
        client_ip: row.client_ip,
        ip_location: row.ip_location,
        user_agent: row.user_agent,
        create_time: row.create_time.timestamp(),
        update_time: row.update_time.map(|time| time.timestamp()),
    }
}

async fn ensure_target_exists(
    db: &DatabaseConnection,
    target_type: i16,
    target_id: i64,
) -> Result<(), ApiError> {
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
        return Err(ApiError::NotFound("comment target not found"));
    }
    Ok(())
}

/// 查询已发布评论。
///
/// 同时提供 `target_type` 与 `target_id` 时只返回该目标的评论；
/// 两者都不提供时返回全站最近的一批评论，供评论中心展示。
///
/// 结果条数由 `query.limit` 控制，并强制不超过 [`MAX_COMMENT_LIMIT`]，
/// 保证任何请求都不会一次性读出整张评论表。
pub async fn find(db: &DatabaseConnection, query: &CommentQuery) -> Result<Vec<Comment>, ApiError> {
    let filter = match (&query.target_type, query.target_id) {
        (Some(target_type), Some(target_id)) => Some((target_type_value(target_type)?, target_id)),
        (None, None) => None,
        _ => {
            return Err(ApiError::BadRequest(
                "target_type and target_id must be provided together",
            ));
        }
    };

    // 指定目标时通常要展示完整讨论，可以多取一些；全站评论中心只取最近一批。
    let default_limit = if filter.is_some() {
        DEFAULT_TARGET_LIMIT
    } else {
        DEFAULT_GLOBAL_LIMIT
    };
    let limit = query
        .limit
        .unwrap_or(default_limit)
        .clamp(1, MAX_COMMENT_LIMIT);

    let mut select = comment::Entity::find()
        .filter(comment::Column::Status.eq(1_i16))
        .order_by_desc(comment::Column::IsTop)
        .order_by_desc(comment::Column::Id)
        .limit(limit);
    if let Some((target_type, target_id)) = filter {
        select = select
            .filter(comment::Column::TargetType.eq(target_type))
            .filter(comment::Column::TargetId.eq(target_id));
    }

    Ok(select.all(db).await?.into_iter().map(to_comment).collect())
}

/// 以当前登录用户身份发表顶层评论或回复，并在同一事务中维护冗余计数。
pub async fn create(
    db: &DatabaseConnection,
    user: &AuthUser,
    request: &CreateCommentRequest,
    client_ip: Option<&str>,
    user_agent: Option<&str>,
) -> Result<Comment, ApiError> {
    // 先做用户级限流，再碰数据库：恶意刷评论不应消耗数据库连接。
    rate_limit::COMMENT_BY_USER
        .check(&format!("user-{}", user.id))
        .map_err(|seconds| ApiError::TooManyRequests("评论太频繁，请稍后再试", seconds))?;

    let target_type = target_type_value(&request.target_type)?;
    let target_id = request.target_id;
    ensure_target_exists(db, target_type, target_id).await?;

    let content = request.content.trim();
    if content.is_empty() {
        return Err(ApiError::BadRequest("content must not be empty"));
    }
    // PostgreSQL 文本列不接受 NUL 字符；提前拒绝，避免数据库报错变成 500。
    if content.contains('\0') {
        return Err(ApiError::BadRequest("content contains invalid characters"));
    }
    if content.chars().count() > MAX_CONTENT_CHARS {
        return Err(ApiError::BadRequest(
            "content must not exceed 1000 characters",
        ));
    }

    let rating = match (target_type, request.rating) {
        (2, Some(_)) => {
            return Err(ApiError::BadRequest(
                "article comments cannot carry a rating",
            ));
        }
        (1, Some(value)) if !(1..=5).contains(&value) => {
            return Err(ApiError::BadRequest("rating must be between 1 and 5"));
        }
        (_, value) => value,
    };

    let client_ip = client_ip
        .filter(|value| value.parse::<IpAddr>().is_ok())
        .map(str::to_string);
    let user_agent = user_agent.map(|value| value.chars().take(512).collect::<String>());
    let username = if user.nickname.trim().is_empty() {
        user.username.clone()
    } else {
        user.nickname.clone()
    };
    let username: String = username.chars().take(50).collect();

    let txn = db.begin().await?;

    let (root_id, parent_id, reply_user_id, reply_username) = match request.parent_id {
        Some(parent_id) => {
            let parent = comment::Entity::find()
                .filter(comment::Column::TargetType.eq(target_type))
                .filter(comment::Column::Id.eq(parent_id))
                .one(&txn)
                .await?
                .ok_or(ApiError::NotFound("parent comment not found"))?;
            if parent.status != 1 {
                return Err(ApiError::BadRequest("parent comment is not published"));
            }
            if parent.target_id != target_id {
                return Err(ApiError::BadRequest(
                    "parent comment belongs to another target",
                ));
            }
            (
                Some(parent.root_id.unwrap_or(parent.id)),
                Some(parent.id),
                parent.user_id,
                Some(parent.username),
            )
        }
        None => (None, None, None, None),
    };

    let active = comment::ActiveModel {
        target_type: Set(target_type),
        target_id: Set(target_id),
        root_id: Set(root_id),
        parent_id: Set(parent_id),
        reply_user_id: Set(reply_user_id),
        reply_username: Set(reply_username),
        user_id: Set(Some(user.id)),
        username: Set(username),
        content: Set(content.to_string()),
        rating: Set(rating),
        like_count: Set(0),
        reply_count: Set(0),
        status: Set(1),
        is_top: Set(false),
        client_ip: Set(client_ip),
        ip_location: Set(None),
        user_agent: Set(user_agent),
        ..Default::default()
    };
    let row = active.insert(&txn).await?;

    let sql = format!(
        "UPDATE {} SET comment_count = comment_count + 1 WHERE id = $1",
        target_table(target_type)
    );
    txn.execute_raw(Statement::from_sql_and_values(
        DbBackend::Postgres,
        &sql,
        [target_id.into()],
    ))
    .await?;
    txn.execute_raw(Statement::from_sql_and_values(
        DbBackend::Postgres,
        "UPDATE users SET comment_count = comment_count + 1 WHERE id = $1",
        [user.id.into()],
    ))
    .await?;
    if let Some(root_id) = root_id {
        txn.execute_raw(Statement::from_sql_and_values(
            DbBackend::Postgres,
            "UPDATE comments SET reply_count = reply_count + 1 \
             WHERE target_type = $1 AND id = $2",
            [target_type.into(), root_id.into()],
        ))
        .await?;
    }

    txn.commit().await?;
    Ok(to_comment(row))
}

/// 软删除评论：本人或管理员可删除；删除顶层评论时一并软删除整楼回复。
pub async fn delete(
    db: &DatabaseConnection,
    user: &AuthUser,
    target_type: &str,
    id: i64,
) -> Result<Comment, ApiError> {
    let target_type = target_type_value(target_type)?;
    let txn = db.begin().await?;

    let row = comment::Entity::find()
        .filter(comment::Column::TargetType.eq(target_type))
        .filter(comment::Column::Id.eq(id))
        .one(&txn)
        .await?
        .ok_or(ApiError::NotFound("comment not found"))?;

    if row.user_id != Some(user.id) && user.role == 0 {
        return Err(ApiError::Forbidden("not allowed to delete this comment"));
    }
    if row.status == 3 {
        txn.commit().await?;
        return Ok(to_comment(row));
    }

    let reply_count = if row.root_id.is_none() {
        let affected = comment::Entity::find()
            .filter(comment::Column::TargetType.eq(target_type))
            .filter(comment::Column::RootId.eq(id))
            .filter(comment::Column::Status.ne(3))
            .count(&txn)
            .await?;
        if affected > 0 {
            txn.execute_raw(Statement::from_sql_and_values(
                DbBackend::Postgres,
                "UPDATE comments SET status = 3, is_top = FALSE \
                 WHERE target_type = $1 AND root_id = $2 AND status <> 3",
                [target_type.into(), id.into()],
            ))
            .await?;
        }
        affected as i64
    } else {
        0
    };

    let mut active = row.clone().into_active_model();
    active.status = Set(3);
    active.is_top = Set(false);
    let updated = active.update(&txn).await?;

    let removed = reply_count + 1;
    let sql = format!(
        "UPDATE {} SET comment_count = GREATEST(comment_count - $2::INTEGER, 0) WHERE id = $1",
        target_table(target_type)
    );
    txn.execute_raw(Statement::from_sql_and_values(
        DbBackend::Postgres,
        &sql,
        [row.target_id.into(), removed.into()],
    ))
    .await?;
    if let Some(user_id) = row.user_id {
        txn.execute_raw(Statement::from_sql_and_values(
            DbBackend::Postgres,
            "UPDATE users SET comment_count = GREATEST(comment_count - $2::INTEGER, 0) WHERE id = $1",
            [user_id.into(), removed.into()],
        ))
        .await?;
    }
    if let Some(root_id) = row.root_id {
        txn.execute_raw(Statement::from_sql_and_values(
            DbBackend::Postgres,
            "UPDATE comments SET reply_count = GREATEST(reply_count - 1, 0) \
             WHERE target_type = $1 AND id = $2",
            [target_type.into(), root_id.into()],
        ))
        .await?;
    }

    txn.commit().await?;
    Ok(to_comment(updated))
}
