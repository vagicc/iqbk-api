//! 图书表的数据查询与数据库模型到 API DTO 的转换。
//!
//! # 服务层负责什么
//!
//! 控制器不理解数据库，实体 `entities::books::Model` 又直接对应表结构。
//! 服务层的职责是“查数据 + 转成前端要的格式”，这样表结构变化时
//! 只需要改这一层，HTTP 接口的 JSON 字段可以保持稳定。
//!
//! # 给 Rust 新手
//!
//! * `row_to_book` 是普通函数，接收所有权 `books::Model`，返回新的 `Book`；
//! * `.into_iter().map(...).collect()` 是 Rust 常见的“逐项转换”写法；
//! * `Option::and_then` / `unwrap_or` 用来安全地处理数据库空值。

use rust_decimal::prelude::ToPrimitive;
use sea_orm::{
    ColumnTrait, DatabaseConnection, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder,
};

use crate::{
    entities::books,
    error::ApiError,
    models::{Book, BookPage},
};

/// 单次书籍列表请求允许的最大条数，避免客户端请求无界数据。
pub const MAX_PAGE_SIZE: u64 = 100;

/// 查询全部图书或按 ID 查询单本图书。
///
/// `id` 为 `None` 时按 ID 倒序返回；为 `Some` 时只筛选对应主键。
/// 目前详情接口用 `Some`，所以实际最多返回一行。
pub async fn find(db: &DatabaseConnection, id: Option<i32>) -> Result<Vec<Book>, ApiError> {
    let mut query = books::Entity::find().order_by_desc(books::Column::Id);
    if let Some(id) = id {
        query = query.filter(books::Column::Id.eq(id));
    }
    Ok(query.all(db).await?.into_iter().map(row_to_book).collect())
}

/// 按页查询书籍，并返回总数供前端计算页码。
///
/// 这里会执行两条 SQL：一条 `COUNT(*)` 求总数，一条带 `LIMIT/OFFSET` 取当前页。
/// `page` 会被夹在合法范围内，避免请求第 9999 页时产生巨大的偏移量。
pub async fn find_page(
    db: &DatabaseConnection,
    page: u64,
    page_size: u64,
    category: Option<&str>,
) -> Result<BookPage, ApiError> {
    let page_size = page_size.clamp(1, MAX_PAGE_SIZE);
    let mut query = books::Entity::find().order_by_desc(books::Column::Id);
    if let Some(category) = category {
        query = query.filter(books::Column::Category.eq(category));
    }

    let total = query.clone().count(db).await?;
    // `div_ceil` 是“向上取整除法”，例如 37 条、每页 18 条需要 3 页。
    let page = page.max(1).min(total.div_ceil(page_size).max(1));
    let items = query
        .paginate(db, page_size)
        .fetch_page(page - 1)
        .await?
        .into_iter()
        .map(row_to_book)
        .collect();

    Ok(BookPage {
        items,
        total,
        page,
        page_size,
    })
}

/// 把数据库行转换成对外 JSON 使用的 `Book`。
///
/// 数据库里的可空字段在这里被“兜底”：`finish` 缺省为 `false`，
/// `collect` 缺省为 `0`，价格转换失败时为 `0.0`。
fn row_to_book(row: books::Model) -> Book {
    Book {
        id: row.id,
        name: row.name,
        author: row.author,
        publisher: row.publisher,
        front_cover: row.front_cover,
        price: row.price.and_then(|price| price.to_f64()).unwrap_or(0.0),
        category_id: row.category_id,
        category: row.category,
        description: row.description,
        finish: row.finish.unwrap_or(false),
        collect: row.collect.unwrap_or(0),
        seo_title: row.seo_title,
        seo_keywords: row.seo_keywords,
        seo_description: row.seo_description,
        create_id: row.create_id,
        create_time: row
            .create_time
            .map(|time| time.and_utc().timestamp())
            .unwrap_or(0),
        comment_count: row.comment_count,
    }
}
