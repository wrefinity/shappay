use sqlx::PgPool;
use uuid::Uuid;
use chrono::{DateTime, Utc};

use crate::errors::app_error::AppError;
use crate::models::qr_code::{QrCode, QrType};

pub struct QrRepository;

impl QrRepository {
    pub async fn create(
        db: &PgPool,
        user_id: Uuid,
        account_id: Uuid,
        qr_type: &str,
        payload: &str,
        image_base64: &str,
        amount_kobo: Option<i64>,
        narration: Option<&str>,
        expires_at: Option<DateTime<Utc>>,
    ) -> Result<QrCode, AppError> {
        let qr = sqlx::query_as!(
            QrCode,
            r#"
            INSERT INTO qr_codes (id, user_id, account_id, qr_type, payload, image_base64,
                                  amount_kobo, narration, is_active, expires_at, scan_count, created_at)
            VALUES ($1, $2, $3, $4::qr_type, $5, $6, $7, $8, true, $9, 0, NOW())
            RETURNING
                id, user_id, account_id,
                qr_type AS "qr_type: QrType",
                payload, image_base64,
                amount_kobo, narration, is_active, expires_at, scan_count, created_at
            "#,
            Uuid::new_v4(),
            user_id,
            account_id,
            qr_type,
            payload,
            image_base64,
            amount_kobo,
            narration,
            expires_at,
        )
        .fetch_one(db)
        .await?;
        Ok(qr)
    }

    pub async fn find_by_id(db: &PgPool, id: Uuid) -> Result<Option<QrCode>, AppError> {
        Ok(sqlx::query_as!(
            QrCode,
            r#"
            SELECT id, user_id, account_id,
                   qr_type AS "qr_type: QrType",
                   payload, image_base64, amount_kobo, narration,
                   is_active, expires_at, scan_count, created_at
            FROM qr_codes WHERE id = $1
            "#,
            id
        )
        .fetch_optional(db)
        .await?)
    }

    pub async fn find_active_static(db: &PgPool, user_id: Uuid) -> Result<Option<QrCode>, AppError> {
        Ok(sqlx::query_as!(
            QrCode,
            r#"
            SELECT id, user_id, account_id,
                   qr_type AS "qr_type: QrType",
                   payload, image_base64, amount_kobo, narration,
                   is_active, expires_at, scan_count, created_at
            FROM qr_codes
            WHERE user_id = $1 AND qr_type = 'static'::qr_type AND is_active = true
            LIMIT 1
            "#,
            user_id
        )
        .fetch_optional(db)
        .await?)
    }

    pub async fn increment_scan_count(db: &PgPool, id: Uuid) -> Result<(), AppError> {
        sqlx::query!(
            "UPDATE qr_codes SET scan_count = scan_count + 1 WHERE id = $1",
            id
        )
        .execute(db)
        .await?;
        Ok(())
    }

    pub async fn deactivate(db: &PgPool, id: Uuid) -> Result<(), AppError> {
        sqlx::query!(
            "UPDATE qr_codes SET is_active = false WHERE id = $1",
            id
        )
        .execute(db)
        .await?;
        Ok(())
    }

    pub async fn deactivate_expired(db: &PgPool) -> Result<u64, AppError> {
        let result = sqlx::query!(
            "UPDATE qr_codes SET is_active = false WHERE expires_at < NOW() AND is_active = true"
        )
        .execute(db)
        .await?;
        Ok(result.rows_affected())
    }
}
