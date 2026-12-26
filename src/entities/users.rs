//! `users` 表的 SeaORM 实体。

use chrono::{DateTime, Utc};
use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
#[sea_orm(table_name = "users")]
/// 本地用户账户模型。
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub username: String,
    pub nickname: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub password_hash: Option<String>,
    pub avatar: Option<String>,
    pub bio: Option<String>,
    pub gender: i16,
    pub role: i16,
    pub status: i16,
    pub email_verified: bool,
    pub phone_verified_at: Option<DateTime<Utc>>,
    pub article_count: i32,
    pub comment_count: i32,
    pub collect_count: i32,
    pub register_ip: Option<IpNetwork>,
    pub last_login_ip: Option<IpNetwork>,
    pub last_login_time: Option<DateTime<Utc>>,
    pub create_time: DateTime<Utc>,
    pub update_time: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Copy, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
