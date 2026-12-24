//! `book_chapters` 表：章节目录和发布状态；正文保存在独立表。

use chrono::NaiveDateTime;
use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
#[sea_orm(table_name = "book_chapters")]
/// 图书章节目录表模型；章节正文位于另一张表。
pub struct Model {
    #[sea_orm(primary_key)]
    /// 章节主键。
    pub id: i32,
    /// 所属图书主键。
    pub book_id: i32,
    /// 所属图书名称快照。
    pub book_name: Option<String>,
    /// 作者快照。
    pub author: Option<String>,
    /// 章节标题。
    pub title: String,
    /// 浏览量。
    pub visit: i64,
    /// 上一章节主键。
    pub previous: Option<i32>,
    /// 下一章节主键。
    pub next: Option<i32>,
    /// 是否发布。
    pub publish: Option<bool>,
    /// SEO 标题。
    pub seo_title: Option<String>,
    /// SEO 关键词。
    pub seo_keywords: Option<String>,
    /// SEO 描述。
    pub seo_description: Option<String>,
    /// 创建人主键。
    pub create_id: Option<i32>,
    /// 创建时间戳或排序时间。
    pub create: Option<i64>,
    /// 最后更新时间。
    pub last_time: Option<NaiveDateTime>,
}

#[derive(Debug, Clone, Copy, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
