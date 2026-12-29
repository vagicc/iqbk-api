//! `article` 表对应的 API DTO。
//!
//! 文章正文很长，放在独立的 `article_content` 表。
//! 列表接口不返回正文，详情接口才填充 `content`，从而减少流量。

use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
/// 文章列表或详情接口使用的 DTO。
pub struct Article {
    /// 文章主键。
    pub id: i32,
    /// 文章标题。
    pub title: String,
    /// 封面地址。
    pub cover: Option<String>,
    /// 摘要；可能由正文截取。
    pub summary: Option<String>,
    /// SEO 标题。
    pub seo_title: Option<String>,
    /// SEO 关键词。
    pub seo_keywords: Option<String>,
    /// SEO 描述。
    pub seo_description: Option<String>,
    /// 分类主键。
    pub category_id: Option<i32>,
    /// 分类名称。
    pub category: Option<String>,
    /// 栏目主键。
    pub columns_id: i32,
    /// 可用状态。
    pub available: i16,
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
    pub create: i64,
    /// Unix 秒时间戳。
    pub last_time: i64,
    /// 正文；列表接口为空字符串。
    pub content: String,
    /// 冗余评论数量。
    pub comment_count: i32,
}
