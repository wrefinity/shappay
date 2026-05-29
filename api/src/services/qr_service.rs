use uuid::Uuid;
use chrono::Utc;

use crate::config::app::AppConfig;
use crate::dto::qr::*;
use crate::errors::app_error::AppError;
use crate::models::qr_code::QrType;
use crate::repositories::account_repository::AccountRepository;
use crate::repositories::qr_repository::QrRepository;
use crate::services::nibss_service::bank_name_from_code;
use crate::utils::nqr::{self, NqrGenerateParams};

pub struct QrService;

impl QrService {
    /// Generate (or return cached) static NQR code for a user.
    pub async fn generate_static(
        db: &sqlx::PgPool,
        config: &AppConfig,
        user_id: Uuid,
        req: GenerateStaticQrRequest,
    ) -> Result<QrResponse, AppError> {
        // Verify account belongs to user
        let account = AccountRepository::find_by_id(db, req.account_id)
            .await?
            .ok_or(AppError::NotFound("Account not found".into()))?;
        if account.user_id != user_id {
            return Err(AppError::Forbidden("Account does not belong to you".into()));
        }

        // Return existing static QR if one exists
        if let Some(existing) = QrRepository::find_active_static(db, user_id).await? {
            return Ok(QrResponse {
                id: existing.id,
                qr_type: existing.qr_type,
                payload: existing.payload,
                image_base64: existing.image_base64.unwrap_or_default(),
                amount_kobo: None,
                narration: None,
                expires_at: None,
            });
        }

        let merchant_name = req.merchant_name
            .unwrap_or_else(|| account.account_name.clone());
        let merchant_city = req.merchant_city
            .unwrap_or_else(|| "Nigeria".into());
        let reference_label = format!("SHAPPAY-{}", Uuid::new_v4().simple());

        let params = NqrGenerateParams {
            merchant_guid: &config.nqr_merchant_guid,
            account_number: &account.account_number,
            bank_code: &account.bank_code,
            merchant_category_code: &config.cbn_merchant_category_code,
            merchant_name: &merchant_name,
            merchant_city: &merchant_city,
            reference_label: &reference_label,
            amount: None,
        };

        let payload = nqr::encode(&params);
        let image_base64 = nqr::generate_qr_image_base64(&payload)?;

        let qr = QrRepository::create(
            db,
            user_id,
            account.id,
            "static",
            &payload,
            &image_base64,
            None,
            None,
            None,
        )
        .await?;

        Ok(QrResponse {
            id: qr.id,
            qr_type: qr.qr_type,
            payload: qr.payload,
            image_base64: qr.image_base64.unwrap_or_default(),
            amount_kobo: None,
            narration: None,
            expires_at: None,
        })
    }

    /// Generate a one-time dynamic NQR code with a pre-set amount.
    pub async fn generate_dynamic(
        db: &sqlx::PgPool,
        config: &AppConfig,
        user_id: Uuid,
        req: GenerateDynamicQrRequest,
    ) -> Result<QrResponse, AppError> {
        use crate::utils::validators::validate_amount_kobo;
        validate_amount_kobo(req.amount_kobo, config.cbn_max_transaction_amount_kobo)?;

        let account = AccountRepository::find_by_id(db, req.account_id)
            .await?
            .ok_or(AppError::NotFound("Account not found".into()))?;
        if account.user_id != user_id {
            return Err(AppError::Forbidden("Account does not belong to you".into()));
        }

        let merchant_name = req.merchant_name
            .unwrap_or_else(|| account.account_name.clone());
        let merchant_city = req.merchant_city.unwrap_or_else(|| "Nigeria".into());
        let reference_label = format!("DYN-{}", Uuid::new_v4().simple());

        // Format amount as decimal string (kobo → naira)
        let amount_naira = format!("{:.2}", req.amount_kobo as f64 / 100.0);

        let params = NqrGenerateParams {
            merchant_guid: &config.nqr_merchant_guid,
            account_number: &account.account_number,
            bank_code: &account.bank_code,
            merchant_category_code: &config.cbn_merchant_category_code,
            merchant_name: &merchant_name,
            merchant_city: &merchant_city,
            reference_label: &reference_label,
            amount: Some(&amount_naira),
        };

        let payload = nqr::encode(&params);
        let image_base64 = nqr::generate_qr_image_base64(&payload)?;

        let expires_at = if config.qr_dynamic_ttl_secs > 0 {
            Some(Utc::now() + chrono::Duration::seconds(config.qr_dynamic_ttl_secs as i64))
        } else {
            None
        };

        let qr = QrRepository::create(
            db,
            user_id,
            account.id,
            "dynamic",
            &payload,
            &image_base64,
            Some(req.amount_kobo),
            req.narration.as_deref(),
            expires_at,
        )
        .await?;

        Ok(QrResponse {
            id: qr.id,
            qr_type: qr.qr_type,
            payload: qr.payload,
            image_base64: qr.image_base64.unwrap_or_default(),
            amount_kobo: qr.amount_kobo,
            narration: qr.narration,
            expires_at: qr.expires_at,
        })
    }

    /// Decode and validate a raw NQR payload scanned from a camera.
    pub async fn scan(
        config: &AppConfig,
        req: ScanQrRequest,
    ) -> Result<QrScanResponse, AppError> {
        let payload = nqr::decode(&req.raw_payload)?;

        // Validate currency
        if payload.currency != config.nqr_currency_code {
            return Err(AppError::QrPayloadFormat(
                format!("Unsupported currency: {}", payload.currency)
            ));
        }

        // Validate country code
        if payload.country_code != config.nqr_country_code {
            return Err(AppError::QrPayloadFormat(
                format!("Unsupported country: {}", payload.country_code)
            ));
        }

        let bank_name = bank_name_from_code(&payload.bank_code);

        // Parse amount from string to kobo
        let amount_kobo = payload.amount.as_ref().and_then(|a| {
            a.parse::<f64>().ok().map(|v| (v * 100.0) as i64)
        });

        Ok(QrScanResponse {
            account_number: payload.account_number,
            account_name: "".into(), // resolved later via NIBSS
            bank_code: payload.bank_code,
            bank_name: bank_name.to_string(),
            merchant_name: payload.merchant_name,
            merchant_city: payload.merchant_city,
            is_dynamic: payload.is_dynamic,
            amount_kobo,
            narration: None,
            reference_label: payload.reference_label,
        })
    }
}
