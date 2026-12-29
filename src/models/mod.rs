//! API 数据模型模块。
//!
//! 这里定义的不是数据库表，而是 **HTTP 接口的 JSON 形状**（DTO）。
//!
//! 为什么要把 DTO 和 Entity 分开？
//! * Entity 跟着数据库列走，列名、类型都固定；
//! * DTO 跟着接口契约走，可以隐藏敏感列（如密码哈希、客户端 IP），
//!   也可以把数据库的 `Decimal`、时间类型转换成 JSON 更友好的数字。
//!
//! # 给 Rust 新手
//!
//! `pub use` 是“重导出”：把子模块里的类型提到 `models::Book` 这样的短路径，
//! 调用方就不必写 `models::books::Book`。

pub mod article;
pub mod article_category;
pub mod article_content;
pub mod auth;
pub mod book_category;
pub mod book_chapters;
pub mod book_chapters_content;
pub mod books;
pub mod collect;
pub mod comment;
pub mod query;
pub mod response;

pub use article::Article;
pub use article_category::ArticleCategory;
pub use article_content::ArticleContent;
pub use auth::{
    AuthResponse, AuthUser, ChangePasswordRequest, ForgotPasswordRequest, ForgotPasswordResponse,
    LoginRequest, MessageResponse, RegisterRequest, ResetPasswordRequest, SendEmailCodeRequest,
    UpdateNicknameRequest, VerifyEmailRequest,
};
pub use book_category::BookCategory;
pub use book_chapters::BookChapter;
pub use book_chapters_content::BookChapterContent;
pub use books::Book;
pub use collect::{
    CollectItem, CollectListQuery, CollectPage, CollectRequest, CollectStatus, CollectStatusQuery,
};
pub use comment::{Comment, CommentTarget, CreateCommentRequest};
pub use query::{BookQuery, CommentQuery, SearchQuery};
pub use response::{BookPage, Bootstrap, SearchOutcome, SearchResult};
