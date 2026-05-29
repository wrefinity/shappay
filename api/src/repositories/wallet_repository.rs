use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::app_error::AppError;
use crate::models::wallet::Wallet;

pub struct WalletRepository;

impl WalletRepository {
    pub async fn create(db: &PgPool, user_id: Uuid) -> Result<Wallet, AppError> {
        Ok(sqlx::query_as!(
            Wallet,
            r#"
            INSERT INTO wallets (id, user_id, balance_kobo, locked_balance_kobo,
                                 currency, is_frozen, created_at, updated_at)
            VALUES ($1, $2, 0, 0, 'NGN', false, NOW(), NOW())
            RETURNING *
            "#,
            Uuid::new_v4(),
            user_id
        )
        .fetch_one(db)
        .await?)
    }

    pub async fn find_by_user(db: &PgPool, user_id: Uuid) -> Result<Option<Wallet>, AppError> {
        Ok(sqlx::query_as!(
            Wallet,
            "SELECT * FROM wallets WHERE user_id = $1",
            user_id
        )
        .fetch_optional(db)
        .await?)
    }

    /// Lock `amount_kobo` from available balance for a pending transaction.
    /// Uses SELECT FOR UPDATE to prevent race conditions.
    pub async fn lock_funds(
        db: &PgPool,
        user_id: Uuid,
        amount_kobo: i64,
    ) -> Result<Wallet, AppError> {
        let mut tx = db.begin().await?;

        let wallet = sqlx::query_as!(
            Wallet,
            "SELECT * FROM wallets WHERE user_id = $1 FOR UPDATE",
            user_id
        )
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(|| AppError::NotFound("Wallet not found".into()))?;

        if wallet.is_frozen {
            return Err(AppError::AccountFrozen);
        }

        let available = wallet.balance_kobo - wallet.locked_balance_kobo;
        if available < amount_kobo {
            return Err(AppError::InsufficientFunds);
        }

        let updated = sqlx::query_as!(
            Wallet,
            r#"
            UPDATE wallets
            SET locked_balance_kobo = locked_balance_kobo + $1, updated_at = NOW()
            WHERE user_id = $2
            RETURNING *
            "#,
            amount_kobo,
            user_id
        )
        .fetch_one(&mut *tx)
        .await?;

        tx.commit().await?;
        Ok(updated)
    }

    /// Debit locked funds after successful transfer.
    pub async fn debit_locked(
        db: &PgPool,
        user_id: Uuid,
        amount_kobo: i64,
    ) -> Result<(), AppError> {
        sqlx::query!(
            r#"
            UPDATE wallets
            SET balance_kobo = balance_kobo - $1,
                locked_balance_kobo = locked_balance_kobo - $1,
                updated_at = NOW()
            WHERE user_id = $2
            "#,
            amount_kobo,
            user_id
        )
        .execute(db)
        .await?;
        Ok(())
    }

    /// Release lock without debiting (transaction failed).
    pub async fn release_lock(
        db: &PgPool,
        user_id: Uuid,
        amount_kobo: i64,
    ) -> Result<(), AppError> {
        sqlx::query!(
            r#"
            UPDATE wallets
            SET locked_balance_kobo = GREATEST(locked_balance_kobo - $1, 0),
                updated_at = NOW()
            WHERE user_id = $2
            "#,
            amount_kobo,
            user_id
        )
        .execute(db)
        .await?;
        Ok(())
    }

    /// Credit funds into wallet (receive transfer / fund wallet).
    pub async fn credit(
        db: &PgPool,
        user_id: Uuid,
        amount_kobo: i64,
    ) -> Result<(), AppError> {
        sqlx::query!(
            r#"
            UPDATE wallets
            SET balance_kobo = balance_kobo + $1, updated_at = NOW()
            WHERE user_id = $2
            "#,
            amount_kobo,
            user_id
        )
        .execute(db)
        .await?;
        Ok(())
    }
}
