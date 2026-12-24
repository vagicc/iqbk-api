//! `book_chapters` 表对应的 API DTO。正文仍由详情查询填充。

use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
/// 图书章节目录或详情接口使用的 DTO。
pub struct BookChapter {
    /// 章节主键。
    pub id: i32,
    /// 所属图书主键。
    pub book_id: i32,
    /// 图书名称快照。
    pub book_name: Option<String>,
    /// 作者快照。
    pub author: Option<String>,
    /// 章节标题。
    pub title: String,
    /// 正文；目录接口为空字符串。
    pub content: String,
    /// 浏览量。
    pub visit: i64,
    /// 上一章节主键。
    pub previous: Option<i32>,
    /// 下一章节主键。
    pub next: Option<i32>,
    /// 是否发布。
    pub publish: bool,
    /// 创建人主键。
    pub create_id: Option<i32>,
    /// 创建时间戳或排序时间。
    pub create: i64,
    /// Unix 秒时间戳。
    pub last_time: i64,
}
