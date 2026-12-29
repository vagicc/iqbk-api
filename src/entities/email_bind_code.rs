//! `email_bind_codes` 表的 SeaORM 实体。
//!
//! 用户在个人中心绑定/更换邮箱时，服务端生成一次性验证码发到目标邮箱，
//! 表中只保存验证码的 SHA-256 哈希，不保存明文。
//! 与 `password_reset_codes` 的区别：额外记录 `email`，
//! 保证验证码只能用于它申请时的那个邮箱，不能被挪用到别的地址。

use chrono::{DateTime, Utc};
use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Eq)]
#[sea_orm(table_name = "email_bind_codes")]
/// 邮箱绑定验证码模型。
pub struct Model {
    /// 主键。
    #[sea_orm(primary_key)]
    pub id: i64,
    /// 申请绑定的用户。
    pub user_id: i32,
    /// 待绑定的目标邮箱（小写比较）。
    pub email: String,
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
