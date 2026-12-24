//! `book_category` 表对应的 API 数据结构。

use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
/// 图书分类的数据结构。
pub struct BookCategory {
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
    /// Unix 秒修改时间。
    pub modify_time: Option<i64>,
    /// 创建人。
    pub create_id: Option<i32>,
    /// Unix 秒创建时间。
    pub create_time: Option<i64>,
}
