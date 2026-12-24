//! 评论表查询及评论目标转换。

use sea_orm::{ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, QueryOrder};

use crate::{
    entities::comment,
    error::ApiError,
    models::{Comment, CommentQuery, CommentTarget},
};

/// 查询评论，可按图书或文章目标筛选。
pub async fn find(db: &DatabaseConnection, query: &CommentQuery) -> Result<Vec<Comment>, ApiError> {
    if query.target_type.is_some() != query.target_id.is_some() {
        return Err(ApiError::BadRequest(
            "target_type and target_id must be provided together",
        ));
    }

    let mut select = comment::Entity::find()
        .order_by_desc(comment::Column::CreateTime)
        .order_by_desc(comment::Column::Id);
    if let Some(target_type) = query.target_type.as_deref() {
        let (target_type_value, target_id) = match (target_type, query.target_id) {
            ("book", Some(target_id)) => (1_i16, target_id),
            ("article", Some(target_id)) => (2_i16, target_id),
            ("book" | "article", None) => return Err(ApiError::BadRequest(
                "target_type and target_id must be provided together",
            )),
            (_, _) => return Err(ApiError::BadRequest("target_type must be book or article")),
        };
        select = select
            .filter(comment::Column::TargetType.eq(target_type_value))
            .filter(comment::Column::TargetId.eq(target_id));
    } else if query.target_id.is_some() {
        return Err(ApiError::BadRequest(
            "target_type and target_id must be provided together",
        ));
    }

    select
        .all(db)
        .await?
        .into_iter()
        .map(|row| {
            let target = match row.target_type {
                1 => CommentTarget::Book(row.target_id),
                2 => CommentTarget::Article(row.target_id),
                _ => return Err(ApiError::Database(sea_orm::DbErr::Custom(
                    "invalid comment target type".into(),
                ))),
            };
            Ok(Comment {
                id: row.id,
                target,
                author: if row.username.is_empty() { "匿名".to_string() } else { row.username },
                content: row.content,
                create_time: row.create_time.and_utc().timestamp(),
            })
        })
        .collect()
}
