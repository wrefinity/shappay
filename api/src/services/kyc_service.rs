use uuid::Uuid;
use crate::config::app::AppConfig;
use crate::dto::kyc::*;
use crate::errors::app_error::AppError;
use crate::models::user::KycLevel;
use crate::repositories::kyc_repository::KycRepository;
use crate::repositories::user_repository::UserRepository;
use crate::utils::validators::{validate_bvn, validate_nin};

pub struct KycService;

impl KycService {
    pub async fn submit_bvn(
        db: &sqlx::PgPool,
        user_id: Uuid,
        req: SubmitBvnRequest,
    ) -> Result<(), AppError> {
        validate_bvn(&req.bvn)?;

        // In production: call NIBSS BVN verification API with BVN + DOB
        // For now: mark as verified (simulate successful NIBSS call)
        KycRepository::upsert_bvn(db, user_id, &req.bvn, true).await?;

        // Upgrade to Tier 2 if BVN verified
        UserRepository::update_kyc_level(db, user_id, "tier2").await?;

        Ok(())
    }

    pub async fn get_status(
        db: &sqlx::PgPool,
        config: &AppConfig,
        user_id: Uuid,
    ) -> Result<KycStatusResponse, AppError> {
        let user = UserRepository::find_by_id(db, user_id)
            .await?
            .ok_or(AppError::NotFound("User not found".into()))?;

        let kyc = KycRepository::find_by_user(db, user_id).await?;

        // CBN tiered limits
        let (daily_limit_kobo, balance_limit_kobo) = match user.kyc_level {
            KycLevel::Tier1 => (2_000_000u64, 5_000_000u64),     // ₦20k daily, ₦50k balance
            KycLevel::Tier2 => (10_000_000u64, 30_000_000u64),   // ₦100k daily, ₦300k balance
            KycLevel::Tier3 => (config.cbn_daily_limit_kobo, u64::MAX), // unlimited
        };

        Ok(KycStatusResponse {
            kyc_level: format!("{:?}", user.kyc_level).to_lowercase(),
            bvn_verified: kyc.as_ref().map(|k| k.bvn_verified).unwrap_or(false),
            nin_verified: kyc.as_ref().map(|k| k.nin_verified).unwrap_or(false),
            document_status: kyc.as_ref()
                .map(|k| format!("{:?}", k.document_status).to_lowercase())
                .unwrap_or("not_submitted".into()),
            daily_limit_kobo,
            balance_limit_kobo,
        })
    }
}
