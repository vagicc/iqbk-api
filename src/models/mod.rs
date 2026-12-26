//! API 数据模型模块。
//!
//! 每张业务表对应一个 DTO 文件；跨表聚合响应和请求参数单独放置。
//!
//! DTO 是服务端与 HTTP 客户端约定的数据格式，不直接暴露数据库 Entity。

pub mod article;
pub mod auth;
pub mod article_category;
pub mod article_content;
pub mod book_category;
pub mod book_chapters;
pub mod book_chapters_content;
pub mod books;
pub mod comment;
pub mod query;
pub mod response;

pub use article::Article;
pub use auth::{AuthResponse, AuthUser, LoginRequest, RegisterRequest};
pub use article_category::ArticleCategory;
pub use article_content::ArticleContent;
pub use book_category::BookCategory;
pub use book_chapters::BookChapter;
pub use book_chapters_content::BookChapterContent;
pub use books::Book;
pub use comment::{Comment, CommentTarget};
pub use query::{CommentQuery, SearchQuery};
pub use response::{Bootstrap, SearchOutcome, SearchResult};
