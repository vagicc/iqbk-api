//! `article` 表：文章元数据；正文位于 `article_content`。

use chrono::NaiveDateTime;
use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
#[sea_orm(table_name = "article")]
/// 文章元数据表模型；正文保存在独立的 article_content 表。
pub struct Model {
    #[sea_orm(primary_key)]
    /// 文章主键。
    pub id: i32,
    /// 文章标题。
    pub title: String,
    /// 封面地址。
    pub cover: Option<String>,
    /// 手工摘要。
    pub summary: Option<String>,
    /// SEO 标题。
    pub seo_title: Option<String>,
    /// SEO 关键词。
    pub seo_keywords: Option<String>,
    /// SEO 描述。
    pub seo_description: Option<String>,
    /// 分类主键。
    pub category_id: Option<i32>,
    /// 分类展示名称。
    pub category: Option<String>,
    /// 栏目主键。
    pub columns_id: i32,
    /// 可用状态。
    pub available: Option<i16>,
    /// 导航主键。
    pub nav_id: Option<i32>,
    /// 浏览量。
    pub visit: i64,
    /// 收藏量。
    pub collect: i64,
    /// 分享量。
    pub share: i64,
    /// 作者用户主键。
    pub user_id: Option<i32>,
    /// 作者展示名。
    pub username: Option<String>,
    /// 创建时间戳或排序时间。
    pub create: Option<i64>,
    /// 最后修改时间。
    pub last_time: Option<NaiveDateTime>,
    ///冗余评论数量。
    pub comment_count: i32,
}

#[derive(Debug, Clone, Copy, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
