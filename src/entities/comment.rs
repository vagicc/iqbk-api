//! `comment` 表：由本项目 migration 创建的书籍/文章评论。

use chrono::NaiveDateTime;
use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
#[sea_orm(table_name = "comment")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub target_type: i16,
    pub target_id: i32,
    pub user_id: Option<i32>,
    pub username: String,
    pub content: String,
    pub create_time: NaiveDateTime,
}

#[derive(Debug, Clone, Copy, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
