//! `book_category` 表：书籍分类及其展示顺序。

use chrono::NaiveDateTime;
use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
#[sea_orm(table_name = "book_category")]
/// 图书分类表模型。
pub struct Model {
    #[sea_orm(primary_key)]
    /// 分类主键。
    pub id: i32,
    /// 分类名称。
    pub category: String,
    /// SEO 标题。
    pub seo_title: Option<String>,
    /// SEO 关键词。
    pub seo_keywords: Option<String>,
    /// SEO 描述。
    pub seo_description: Option<String>,
    /// 是否展示。
    pub show: Option<bool>,
    /// 排序值。
    pub order_by: Option<i16>,
    /// 最后修改人。
    pub modify_id: Option<i32>,
    /// 最后修改时间。
    pub modify_time: Option<NaiveDateTime>,
    /// 创建人。
    pub create_id: Option<i32>,
    /// 创建时间。
    pub create_time: Option<NaiveDateTime>,
}

#[derive(Debug, Clone, Copy, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
