//! 收藏 API 的请求和响应 DTO。
//!
//! 收藏同时支持书籍和文章，所以用 `target_type` 区分：
//! `1` 表示书籍，`2` 表示文章。
//!
//! # 给 Rust 新手
//!
//! `Option<T>` 在这里表示“查询参数可以不传”。
//! 例如 `limit` 不传时是 `None`，服务层会用默认值。

use serde::{Deserialize, Serialize};

/// 创建、删除收藏时指定的目标。
#[derive(Clone, Debug, Deserialize)]
pub struct CollectRequest {
    /// 1=书籍，2=文章。
    pub target_type: i16,
    /// 书籍或文章的 ID。
    pub target_id: i64,
}

/// 查询某条内容的收藏状态。
#[derive(Clone, Debug, Deserialize)]
pub struct CollectStatusQuery {
    /// 1=书籍，2=文章。
    pub target_type: i16,
    /// 书籍或文章的 ID。
    pub target_id: i64,
}

/// 查询当前用户的收藏列表。
#[derive(Clone, Debug, Deserialize)]
pub struct CollectListQuery {
    /// 可选类型过滤：1=书籍，2=文章。
    pub target_type: Option<i16>,
    /// Keyset 游标；只返回比该收藏记录 ID 更早的条目。
    pub before_id: Option<i64>,
    /// 每页数量，服务端会限制最大值。
    pub limit: Option<u64>,
}

/// 指定内容的收藏状态和收藏总数。
#[derive(Clone, Debug, Serialize)]
pub struct CollectStatus {
    /// 当前用户是否已收藏。
    pub collected: bool,
    /// 该内容被多少人收藏。
    pub count: u64,
}

/// 当前用户的一条收藏记录。
#[derive(Clone, Debug, Serialize)]
pub struct CollectItem {
    /// 收藏记录主键，同时作为游标。
    pub id: i64,
    /// 1=书籍，2=文章。
    pub target_type: i16,
    /// 目标 ID。
    pub target_id: i64,
    /// 目标标题；目标被删除时是占位文字。
    pub title: String,
    /// 目标分类。
    pub category: Option<String>,
    /// 目标作者。
    pub author: Option<String>,
    /// Unix 秒收藏时间。
    pub create_time: i64,
}

/// Keyset 分页的收藏列表响应。
///
/// 和“页码分页”不同，keyset 分页用“上一页最后一条的 ID”作为游标，
/// 数据新增时也不会出现重复或漏项。
#[derive(Clone, Debug, Serialize)]
pub struct CollectPage {
    /// 当前页收藏。
    pub items: Vec<CollectItem>,
    /// 下一页游标；没有更多时为 `None`。
    pub next_cursor: Option<i64>,
    /// 是否还有下一页。
    pub has_more: bool,
}
