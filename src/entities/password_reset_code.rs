//! `password_reset_codes` 表的 SeaORM 实体。
//!
//! 表中只保存验证码的 SHA-256 哈希，不保存明文验证码；
//! 一条记录对应一次“忘记密码”申请，成功使用或过期后作废。

use chrono::{DateTime, Utc};
use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Eq)]
#[sea_orm(table_name = "password_reset_codes")]
/// 密码找回验证码模型。
pub struct Model {
    /// 主键。
    #[sea_orm(primary_key)]
    pub id: i64,
    /// 申请验证码的用户。
    pub user_id: i32,
    /// 验证码哈希（SHA-256 十六进制）。
    pub code_hash: String,
    /// 过期时间。
    pub expires_at: DateTime<Utc>,
    /// 已尝试次数。
    pub attempts: i16,
    /// 是否已使用或作废。
    pub used: bool,
    /// 创建时间。
    pub create_time: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, EnumIter, DeriveRelation)]
pub enum Relation {
    /// 验证码属于一个用户。
    #[sea_orm(
        belongs_to = "super::users::Entity",
        from = "Column::UserId",
        to = "super::users::Column::Id"
    )]
    User,
}

impl Related<super::users::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::User.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
