//! `book_category` 表：书籍分类及其展示顺序。

use chrono::NaiveDateTime;
use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
#[sea_orm(table_name = "book_category")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub category: String,
    pub seo_title: Option<String>,
    pub seo_keywords: Option<String>,
    pub seo_description: Option<String>,
    pub show: Option<bool>,
    pub order_by: Option<i16>,
    pub modify_id: Option<i32>,
    pub modify_time: Option<NaiveDateTime>,
    pub create_id: Option<i32>,
    pub create_time: Option<NaiveDateTime>,
}

#[derive(Debug, Clone, Copy, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
