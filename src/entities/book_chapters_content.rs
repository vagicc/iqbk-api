//! `book_chapters_content` 表：与章节一对一的长正文。

use chrono::NaiveDateTime;
use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
#[sea_orm(table_name = "book_chapters_content")]
/// 章节正文表模型；主键同时也是对应章节的外键。
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    /// 对应 book_chapters 表的主键。
    pub chapter_id: i32,
    /// 完整章节正文。
    pub content: String,
    /// 正文最后更新时间。
    pub last_time: Option<NaiveDateTime>,
}

#[derive(Debug, Clone, Copy, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
