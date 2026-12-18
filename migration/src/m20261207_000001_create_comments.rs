//! 创建书籍和文章共用的评论表。
//!
//! 目标通过类型 + ID 表示，所以 `target_id` 不设置单表外键；查询时由 API
//! 校验类型，未来写接口必须在事务中确认对应书籍/文章存在并已发布。

use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                r#"
                CREATE TABLE comment (
                    id SERIAL PRIMARY KEY,
                    target_type SMALLINT NOT NULL CHECK (target_type IN (1, 2)),
                    target_id INTEGER NOT NULL CHECK (target_id > 0),
                    user_id INTEGER,
                    username CHARACTER VARYING(50) NOT NULL,
                    content CHARACTER VARYING(1000) NOT NULL CHECK (length(trim(content)) > 0),
                    create_time TIMESTAMP WITHOUT TIME ZONE NOT NULL DEFAULT clock_timestamp()
                );
                CREATE INDEX idx_comment_target
                    ON comment (target_type, target_id, create_time DESC);
                CREATE INDEX idx_comment_user_id ON comment (user_id);
                COMMENT ON TABLE comment IS '书籍和文章评论表';
                COMMENT ON COLUMN comment.target_type IS '评论目标类型：1=书籍，2=文章';
                COMMENT ON COLUMN comment.target_id IS '评论目标 ID';
                COMMENT ON COLUMN comment.user_id IS '发表评论的用户 ID，认证接入后填写';
                COMMENT ON COLUMN comment.username IS '评论人展示名';
                COMMENT ON COLUMN comment.content IS '评论正文';
                COMMENT ON COLUMN comment.create_time IS '评论创建时间';
                "#,
            )
            .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared("DROP TABLE IF EXISTS comment")
            .await?;
        Ok(())
    }
}
