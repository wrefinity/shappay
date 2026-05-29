use sqlx::PgPool;
use uuid::Uuid;
use crate::errors::app_error::AppError;
use crate::models::token::Token;

pub struct TokenRepository;

impl TokenRepository {
    pub async fn create(
        db: &PgPool,
        token: &str,
        email: &str,
    ) -> Result<Token, AppError> {
        let token_record = sqlx::query_as!(
            Token,
            r#"
            INSERT INTO verification_tokens (id, token, email, is_revoked, is_used, created_at, expires_at)
            VALUES ($1, $2, $3, false, false, NOW(), NOW() + INTERVAL '1 hour')
            RETURNING id, token, email, created_at, expires_at, is_revoked, is_used
            "#,
            Uuid::new_v4(),
            token,
            email,
        )
        .fetch_one(db)
        .await?;

        Ok(token_record)
    }

    pub async fn find_by_token(db: &PgPool, token: &str) -> Result<Option<Token>, AppError> {
        Ok(sqlx::query_as!(
            Token,
            r#"
            SELECT id, token, email, created_at, expires_at, is_revoked, is_used
            FROM verification_tokens
            WHERE token = $1
            "#,
            token
        )
        .fetch_optional(db)
        .await?)
    }

    pub async fn revoke(db: &PgPool, token_id: Uuid) -> Result<(), AppError> {
        sqlx::query!(
            "UPDATE verification_tokens SET is_revoked = true WHERE id = $1",
            token_id
        )
        .execute(db)
        .await?;
        Ok(())
    }

    pub async fn mark_as_used(db: &PgPool, token_id: Uuid) -> Result<(), AppError> {
        sqlx::query!(
            "UPDATE verification_tokens SET is_used = true WHERE id = $1",
            token_id
        )
        .execute(db)
        .await?;
        Ok(())
    }
}
