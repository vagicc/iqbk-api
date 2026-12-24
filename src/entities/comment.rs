//! `comment` 表：由本项目 migration 创建的书籍/文章评论。

use chrono::NaiveDateTime;
use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
#[sea_orm(table_name = "comment")]
/// 评论表模型。
pub struct Model {
    #[sea_orm(primary_key)]
    /// 评论主键。
    pub id: i32,
    /// 目标类型：1 表示图书，2 表示文章。
    pub target_type: i16,
    /// 对应目标表的主键。
    pub target_id: i32,
    /// 评论用户主键；认证接入前可能为空。
    pub user_id: Option<i32>,
    /// 评论人展示名。
    pub username: String,
    /// 评论正文。
    pub content: String,
    /// 评论创建时间。
    pub create_time: NaiveDateTime,
}

#[derive(Debug, Clone, Copy, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
