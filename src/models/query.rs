//! API URL 查询参数 DTO。
//!
//! Axum 的 `Query<T>` 会把 `?page=2&page_size=18` 这样的查询串反序列化成结构体。
//!
//! # 给 Rust 新手
//!
//! `Option<u64>` 表示参数可以缺省；`#[derive(Default)]` 让结构体可以
//! 用 `BookQuery::default()` 快速构造“全部字段为 None”的实例，方便测试。

/// 全文搜索接口的查询参数。
#[derive(serde::Deserialize)]
pub struct SearchQuery {
    /// 用户输入的搜索关键词。
    pub q: String,
}

/// 书籍列表的分页和可选分类参数。
#[derive(serde::Deserialize, Default)]
pub struct BookQuery {
    /// 从 1 开始的页码。
    pub page: Option<u64>,
    /// 每页条数；服务端会限制最大值。
    pub page_size: Option<u64>,
    /// 可选的分类名称；空值和“全部”表示不筛选。
    pub category: Option<String>,
}

impl BookQuery {
    /// 将外部参数规范化为合法的 1-based 页码和每页条数。
    ///
    /// `clamp(1, MAX_PAGE_SIZE)` 会把超出范围的值夹到边界内，
    /// 因此客户端传 `page_size=100000` 也只会拿到 100 条。
    pub fn pagination(&self) -> (u64, u64) {
        let page = self.page.unwrap_or(1).max(1);
        let page_size = self
            .page_size
            .unwrap_or(18)
            .clamp(1, crate::services::books::MAX_PAGE_SIZE);
        (page, page_size)
    }

    /// 返回实际需要应用的分类筛选值。
    ///
    /// 空字符串和“全部”都视为“不筛选”，返回 `None`。
    pub fn category_filter(&self) -> Option<&str> {
        self.category
            .as_deref()
            .map(str::trim)
            .filter(|category| !category.is_empty() && *category != "全部")
    }
}

#[cfg(test)]
mod tests {
    use super::BookQuery;

    #[test]
    fn book_pagination_defaults_and_clamps_limits() {
        assert_eq!(BookQuery::default().pagination(), (1, 18));
        assert_eq!(
            BookQuery {
                page: Some(0),
                page_size: Some(0),
                category: None,
            }
            .pagination(),
            (1, 1)
        );
        assert_eq!(
            BookQuery {
                page: Some(3),
                page_size: Some(500),
                category: None,
            }
            .pagination(),
            (3, 100)
        );
    }

    #[test]
    fn book_category_filter_ignores_all_and_blank_values() {
        assert_eq!(
            BookQuery {
                category: Some(" 科幻 ".to_string()),
                ..BookQuery::default()
            }
            .category_filter(),
            Some("科幻")
        );
        for category in [Some("全部"), Some("  "), None] {
            assert_eq!(
                BookQuery {
                    category: category.map(str::to_string),
                    ..BookQuery::default()
                }
                .category_filter(),
                None
            );
        }
    }
}

/// 评论筛选参数。
///
/// `target_type` 和 `target_id` 必须同时出现；类型只接受 `book` 或 `article`。
#[derive(serde::Deserialize)]
pub struct CommentQuery {
    /// 评论目标类型：`book` 或 `article`。
    pub target_type: Option<String>,
    /// 评论目标在对应表中的主键。
    pub target_id: Option<i64>,
    /// 可选返回条数；服务端会限制最大值，未提供时使用默认值。
    pub limit: Option<u64>,
}
