use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::app_error::AppError;
use crate::models::kyc::{DocumentType, KycDocumentStatus, KycRecord};

pub struct KycRepository;

impl KycRepository {
    pub async fn find_by_user(db: &PgPool, user_id: Uuid) -> Result<Option<KycRecord>, AppError> {
        Ok(sqlx::query_as!(
            KycRecord,
            r#"
            SELECT id, user_id, bvn, nin, bvn_verified, nin_verified,
                   document_type AS "document_type: DocumentType",
                   document_url,
                   document_status AS "document_status: KycDocumentStatus",
                   liveness_score, reviewer_id, rejection_reason,
                   submitted_at, verified_at, created_at, updated_at
            FROM kyc_records WHERE user_id = $1
            "#,
            user_id
        )
        .fetch_optional(db)
        .await?)
    }

    pub async fn upsert_bvn(
        db: &PgPool,
        user_id: Uuid,
        bvn: &str,
        verified: bool,
    ) -> Result<(), AppError> {
        sqlx::query!(
            r#"
            INSERT INTO kyc_records (id, user_id, bvn, bvn_verified, nin_verified,
                                     document_status, created_at, updated_at)
            VALUES ($1, $2, $3, $4, false, 'not_submitted'::kyc_document_status, NOW(), NOW())
            ON CONFLICT (user_id) DO UPDATE
            SET bvn = $3, bvn_verified = $4, updated_at = NOW()
            "#,
            Uuid::new_v4(),
            user_id,
            bvn,
            verified
        )
        .execute(db)
        .await?;
        Ok(())
    }

    pub async fn update_document(
        db: &PgPool,
        user_id: Uuid,
        document_type: &str,
        document_url: &str,
    ) -> Result<(), AppError> {
        sqlx::query!(
            r#"
            UPDATE kyc_records
            SET document_type = $1::document_type,
                document_url = $2,
                document_status = 'pending'::kyc_document_status,
                submitted_at = NOW(),
                updated_at = NOW()
            WHERE user_id = $3
            "#,
            document_type,
            document_url,
            user_id
        )
        .execute(db)
        .await?;
        Ok(())
    }
}
