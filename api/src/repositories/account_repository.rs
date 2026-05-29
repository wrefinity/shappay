use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::app_error::AppError;
use crate::models::account::Account;

pub struct AccountRepository;

impl AccountRepository {
    pub async fn create(
        db: &PgPool,
        user_id: Uuid,
        bank_code: &str,
        bank_name: &str,
        account_number: &str,
        account_name: &str,
        is_primary: bool,
    ) -> Result<Account, AppError> {
        let account = sqlx::query_as!(
            Account,
            r#"
            INSERT INTO accounts (id, user_id, bank_code, bank_name, account_number, account_name,
                                  is_primary, is_verified, created_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, true, NOW())
            RETURNING *
            "#,
            Uuid::new_v4(),
            user_id,
            bank_code,
            bank_name,
            account_number,
            account_name,
            is_primary,
        )
        .fetch_one(db)
        .await?;
        Ok(account)
    }

    pub async fn find_by_id(db: &PgPool, id: Uuid) -> Result<Option<Account>, AppError> {
        Ok(sqlx::query_as!(Account, "SELECT * FROM accounts WHERE id = $1", id)
            .fetch_optional(db)
            .await?)
    }

    pub async fn find_by_user(db: &PgPool, user_id: Uuid) -> Result<Vec<Account>, AppError> {
        Ok(sqlx::query_as!(
            Account,
            "SELECT * FROM accounts WHERE user_id = $1 ORDER BY is_primary DESC, created_at ASC",
            user_id
        )
        .fetch_all(db)
        .await?)
    }

    pub async fn find_primary(db: &PgPool, user_id: Uuid) -> Result<Option<Account>, AppError> {
        Ok(sqlx::query_as!(
            Account,
            "SELECT * FROM accounts WHERE user_id = $1 AND is_primary = true LIMIT 1",
            user_id
        )
        .fetch_optional(db)
        .await?)
    }

    pub async fn account_exists(
        db: &PgPool,
        user_id: Uuid,
        account_number: &str,
        bank_code: &str,
    ) -> Result<bool, AppError> {
        let row = sqlx::query!(
            "SELECT id FROM accounts WHERE user_id = $1 AND account_number = $2 AND bank_code = $3",
            user_id,
            account_number,
            bank_code
        )
        .fetch_optional(db)
        .await?;
        Ok(row.is_some())
    }

    pub async fn set_primary(db: &PgPool, user_id: Uuid, account_id: Uuid) -> Result<(), AppError> {
        let mut tx = db.begin().await?;
        sqlx::query!(
            "UPDATE accounts SET is_primary = false WHERE user_id = $1",
            user_id
        )
        .execute(&mut *tx)
        .await?;
        sqlx::query!(
            "UPDATE accounts SET is_primary = true WHERE id = $1 AND user_id = $2",
            account_id,
            user_id
        )
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(())
    }
}
