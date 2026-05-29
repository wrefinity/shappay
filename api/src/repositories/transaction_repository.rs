use sqlx::PgPool;
use uuid::Uuid;
use serde_json::Value;

use crate::errors::app_error::AppError;
use crate::models::transaction::{Transaction, TransactionStatus, TransactionType};

pub struct TransactionRepository;

impl TransactionRepository {
    pub async fn create(
        db: &PgPool,
        reference: &str,
        idempotency_key: &str,
        sender_id: Uuid,
        receiver_id: Option<Uuid>,
        amount_kobo: i64,
        currency: &str,
        transaction_type: &str,
        source_account_number: &str,
        source_bank_code: &str,
        dest_account_number: &str,
        dest_bank_code: &str,
        narration: Option<&str>,
        qr_code_id: Option<Uuid>,
    ) -> Result<Transaction, AppError> {
        let tx = sqlx::query_as!(
            Transaction,
            r#"
            INSERT INTO transactions (
                id, reference, idempotency_key, sender_id, receiver_id,
                amount_kobo, currency, transaction_type, status,
                source_account_number, source_bank_code,
                dest_account_number, dest_bank_code,
                narration, qr_code_id, created_at
            ) VALUES (
                $1, $2, $3, $4, $5, $6, $7,
                $8::transaction_type, 'pending'::transaction_status,
                $9, $10, $11, $12, $13, $14, NOW()
            )
            RETURNING
                id, reference, idempotency_key, sender_id, receiver_id,
                amount_kobo, currency,
                transaction_type AS "transaction_type: TransactionType",
                status AS "status: TransactionStatus",
                source_account_number, source_bank_code,
                dest_account_number, dest_bank_code,
                narration, qr_code_id, nip_session_id,
                gateway_metadata, failure_reason, reversed_at,
                created_at, completed_at
            "#,
            Uuid::new_v4(),
            reference,
            idempotency_key,
            sender_id,
            receiver_id,
            amount_kobo,
            currency,
            transaction_type,
            source_account_number,
            source_bank_code,
            dest_account_number,
            dest_bank_code,
            narration,
            qr_code_id,
        )
        .fetch_one(db)
        .await?;
        Ok(tx)
    }

    pub async fn find_by_id(db: &PgPool, id: Uuid) -> Result<Option<Transaction>, AppError> {
        Ok(sqlx::query_as!(
            Transaction,
            r#"
            SELECT id, reference, idempotency_key, sender_id, receiver_id,
                   amount_kobo, currency,
                   transaction_type AS "transaction_type: TransactionType",
                   status AS "status: TransactionStatus",
                   source_account_number, source_bank_code,
                   dest_account_number, dest_bank_code,
                   narration, qr_code_id, nip_session_id,
                   gateway_metadata, failure_reason, reversed_at,
                   created_at, completed_at
            FROM transactions WHERE id = $1
            "#,
            id
        )
        .fetch_optional(db)
        .await?)
    }

    pub async fn find_by_reference(db: &PgPool, reference: &str) -> Result<Option<Transaction>, AppError> {
        Ok(sqlx::query_as!(
            Transaction,
            r#"
            SELECT id, reference, idempotency_key, sender_id, receiver_id,
                   amount_kobo, currency,
                   transaction_type AS "transaction_type: TransactionType",
                   status AS "status: TransactionStatus",
                   source_account_number, source_bank_code,
                   dest_account_number, dest_bank_code,
                   narration, qr_code_id, nip_session_id,
                   gateway_metadata, failure_reason, reversed_at,
                   created_at, completed_at
            FROM transactions WHERE reference = $1
            "#,
            reference
        )
        .fetch_optional(db)
        .await?)
    }

    pub async fn find_by_idempotency_key(
        db: &PgPool,
        key: &str,
    ) -> Result<Option<Transaction>, AppError> {
        Ok(sqlx::query_as!(
            Transaction,
            r#"
            SELECT id, reference, idempotency_key, sender_id, receiver_id,
                   amount_kobo, currency,
                   transaction_type AS "transaction_type: TransactionType",
                   status AS "status: TransactionStatus",
                   source_account_number, source_bank_code,
                   dest_account_number, dest_bank_code,
                   narration, qr_code_id, nip_session_id,
                   gateway_metadata, failure_reason, reversed_at,
                   created_at, completed_at
            FROM transactions WHERE idempotency_key = $1
            "#,
            key
        )
        .fetch_optional(db)
        .await?)
    }

    pub async fn list_for_user(
        db: &PgPool,
        user_id: Uuid,
        limit: i64,
        offset: i64,
    ) -> Result<(Vec<Transaction>, i64), AppError> {
        let total: i64 = sqlx::query_scalar!(
            "SELECT COUNT(*) FROM transactions WHERE sender_id = $1 OR receiver_id = $1",
            user_id
        )
        .fetch_one(db)
        .await?
        .unwrap_or(0);

        let items = sqlx::query_as!(
            Transaction,
            r#"
            SELECT id, reference, idempotency_key, sender_id, receiver_id,
                   amount_kobo, currency,
                   transaction_type AS "transaction_type: TransactionType",
                   status AS "status: TransactionStatus",
                   source_account_number, source_bank_code,
                   dest_account_number, dest_bank_code,
                   narration, qr_code_id, nip_session_id,
                   gateway_metadata, failure_reason, reversed_at,
                   created_at, completed_at
            FROM transactions
            WHERE sender_id = $1 OR receiver_id = $1
            ORDER BY created_at DESC
            LIMIT $2 OFFSET $3
            "#,
            user_id,
            limit,
            offset
        )
        .fetch_all(db)
        .await?;

        Ok((items, total))
    }

    pub async fn update_status(
        db: &PgPool,
        id: Uuid,
        status: &str,
        failure_reason: Option<&str>,
        nip_session_id: Option<&str>,
        gateway_metadata: Option<&Value>,
    ) -> Result<(), AppError> {
        sqlx::query!(
            r#"
            UPDATE transactions
            SET status = $1::transaction_status,
                failure_reason = $2,
                nip_session_id = $3,
                gateway_metadata = $4,
                completed_at = CASE WHEN $1 IN ('success','failed','reversed') THEN NOW() ELSE NULL END
            WHERE id = $5
            "#,
            status,
            failure_reason,
            nip_session_id,
            gateway_metadata,
            id
        )
        .execute(db)
        .await?;
        Ok(())
    }

    pub async fn daily_total_kobo(db: &PgPool, user_id: Uuid) -> Result<i64, AppError> {
        let total = sqlx::query_scalar!(
            r#"
            SELECT COALESCE(SUM(amount_kobo), 0)
            FROM transactions
            WHERE sender_id = $1
              AND status IN ('pending','processing','success')
              AND created_at >= NOW() - INTERVAL '1 day'
            "#,
            user_id
        )
        .fetch_one(db)
        .await?
        .unwrap_or(0);
        Ok(total)
    }
}
