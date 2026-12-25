//! `comments` 分区表：按 target_type 列表分区的通用评论表。

use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
#[sea_orm(table_name = "comments")]
/// 评论分区表在 SeaORM 中的行模型。
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    /// 分区键，也是复合主键的一部分。
    pub target_type: i16,
    #[sea_orm(primary_key, auto_increment = false)]
    /// 评论主键；分区共享全局序列。
    pub id: i64,
    /// 评论目标主键。
    pub target_id: i64,
    /// 顶层评论主键；顶层评论为空。
    pub root_id: Option<i64>,
    ///直接父评论主键；顶层评论为空。
    pub parent_id: Option<i64>,
    /// 被回复者用户主键。
    pub reply_user_id: Option<i32>,
    /// 被回复者昵称快照。
    pub reply_username: Option<String>,
    /// 评论用户主键；游客可为空。
    pub user_id: Option<i32>,
    /// 评论人昵称快照。
    pub username: String,
    /// 评论正文。
    pub content: String,
    /// 仅书籍评论使用的评分。
    pub rating: Option<i16>,
    /// 点赞数。
    pub like_count: i32,
    /// 回复数。
    pub reply_count: i32,
    /// 状态：0待审、1已发布、2拒绝、3已删除。
    pub status: i16,
    /// 是否置顶。
    pub is_top: bool,
    #[sea_orm(
        column_type = r#"custom("INET")"#,
        select_as = "TEXT",
        save_as = "INET"
    )]
    /// 发布 IP；数据库 INET 映射为文本。
    pub client_ip: Option<String>,
    /// IP 归属地。
    pub ip_location: Option<String>,
    /// 客户端 User-Agent。
    pub user_agent: Option<String>,
    /// 创建时间。
    pub create_time: DateTimeWithTimeZone,
    /// 最后更新时间；由触发器维护。
    pub update_time: Option<DateTimeWithTimeZone>,
}

#[derive(Debug, Clone, Copy, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
