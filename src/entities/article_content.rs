//! `article_content` 表：与文章一对一的长正文。

use chrono::NaiveDateTime;
use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
#[sea_orm(table_name = "article_content")]
/// 文章正文表模型；主键同时也是对应文章的外键。
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    /// 对应 article 表的主键。
    pub article_id: i32,
    /// 完整文章正文。
    pub content: String,
    /// 正文最后更新时间。
    pub last_time: Option<NaiveDateTime>,
}

#[derive(Debug, Clone, Copy, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
