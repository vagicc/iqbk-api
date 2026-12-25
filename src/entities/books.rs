//! `books` 表：书籍基本信息。正文不在本表中。

use chrono::NaiveDateTime;
use rust_decimal::Decimal;
use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
#[sea_orm(table_name = "books")]
/// 图书表在 SeaORM 中的完整行模型。
pub struct Model {
    #[sea_orm(primary_key)]
    /// 图书主键。
    pub id: i32,
    /// 图书名称。
    pub name: String,
    /// 作者；数据库允许为空。
    pub author: Option<String>,
    /// 出版社；数据库允许为空。
    pub publisher: Option<String>,
    /// 封面地址；数据库允许为空。
    pub front_cover: Option<String>,
    #[sea_orm(
        column_type = r#"custom("MONEY")"#,
        select_as = "NUMERIC",
        save_as = "MONEY"
    )]
    /// 价格；数据库列为 MONEY，查询时转换为 NUMERIC 再映射为 Decimal。
    pub price: Option<Decimal>,
    /// 分类主键，可能为空。
    pub category_id: Option<i32>,
    /// 分类展示名称，可能为空。
    pub category: Option<String>,
    /// 图书描述摘要。
    pub description: Option<String>,
    /// 是否完结。
    pub finish: Option<bool>,
    /// 收藏数量。
    pub collect: Option<i64>,
    /// SEO 标题。
    pub seo_title: Option<String>,
    /// SEO 关键词。
    pub seo_keywords: Option<String>,
    /// SEO 描述。
    pub seo_description: Option<String>,
    /// 创建人主键。
    pub create_id: Option<i32>,
    /// 创建时间。
    pub create_time: Option<NaiveDateTime>,
    ///冗余评论数量。
    pub comment_count: i32,
}

#[derive(Debug, Clone, Copy, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
