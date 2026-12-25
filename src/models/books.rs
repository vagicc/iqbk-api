//! `books` 表对应的 API DTO。

use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
/// 图书列表和详情接口使用的 API DTO。
pub struct Book {
    /// 图书主键。
    pub id: i32,
    /// 图书名称。
    pub name: String,
    /// 作者。
    pub author: Option<String>,
    /// 出版社。
    pub publisher: Option<String>,
    /// 封面地址。
    pub front_cover: Option<String>,
    /// 数值价格，转换自数据库 Decimal。
    pub price: f64,
    /// 分类主键。
    pub category_id: Option<i32>,
    /// 分类名称。
    pub category: Option<String>,
    /// 图书简介。
    pub description: Option<String>,
    /// 是否完结；数据库空值按 false。
    pub finish: bool,
    /// 收藏数；数据库空值按 0。
    pub collect: i64,
    /// SEO 标题。
    pub seo_title: Option<String>,
    /// SEO 关键词。
    pub seo_keywords: Option<String>,
    /// SEO 描述。
    pub seo_description: Option<String>,
    /// 创建人主键。
    pub create_id: Option<i32>,
    /// Unix 秒时间戳。
    pub create_time: i64,
    ///冗余评论数量。
    pub comment_count: i32,
}
