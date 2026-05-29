use uuid::Uuid;
use chrono::Utc;
use serde_json::json;

use crate::config::app::AppConfig;
use crate::dto::transaction::*;
use crate::errors::app_error::AppError;
use crate::models::transaction::TransactionStatus;
use crate::repositories::{
    account_repository::AccountRepository,
    transaction_repository::TransactionRepository,
    wallet_repository::WalletRepository,
    audit_repository::AuditRepository,
};
use crate::services::nibss_service::NibssService;
use crate::utils::{crypto, validators};

pub struct TransactionService;

impl TransactionService {
    /// Initiate a NIP interbank transfer (triggered by QR scan or manual entry).
    pub async fn initiate_nip_transfer(
        db: &sqlx::PgPool,
        config: &AppConfig,
        sender_id: Uuid,
        req: InitiateTransferRequest,
    ) -> Result<TransactionResponse, AppError> {
        // 1. Validate inputs
        validators::validate_account_number(&req.dest_account_number)?;
        validators::validate_bank_code(&req.dest_bank_code)?;
        validators::validate_amount_kobo(req.amount_kobo, config.cbn_max_transaction_amount_kobo)?;

        // 2. Check idempotency — prevent duplicate transactions
        if let Some(existing) = TransactionRepository::find_by_idempotency_key(
            db, &req.idempotency_key
        ).await? {
            return Ok(Self::to_response(existing));
        }

        // 3. Verify source account belongs to sender
        let source_account = AccountRepository::find_by_id(db, req.source_account_id)
            .await?
            .ok_or(AppError::NotFound("Source account not found".into()))?;
        if source_account.user_id != sender_id {
            return Err(AppError::Forbidden("Source account does not belong to you".into()));
        }

        // 4. Verify PIN
        let user = crate::repositories::user_repository::UserRepository::find_by_id(db, sender_id)
            .await?
            .ok_or(AppError::NotFound("User not found".into()))?;
        let pin_hash = user.pin_hash.ok_or(AppError::Validation(
            "Transaction PIN not set. Please set a PIN first.".into(),
        ))?;
        if !crypto::verify_pin(&req.pin, &pin_hash, &config.pin_encryption_key)? {
            return Err(AppError::InvalidPin);
        }

        // 5. CBN daily limit check
        let daily_total = TransactionRepository::daily_total_kobo(db, sender_id).await?;
        if daily_total + req.amount_kobo > config.cbn_daily_limit_kobo as i64 {
            return Err(AppError::DailyLimitExceeded);
        }

        // 6. Lock funds in wallet
        WalletRepository::lock_funds(db, sender_id, req.amount_kobo).await?;

        // 7. Generate NIP reference
        let nibss = NibssService::new(config.clone());
        let session_id = nibss.generate_session_id();
        let reference = Self::generate_reference();

        // 8. Create transaction record (PENDING)
        let tx = TransactionRepository::create(
            db,
            &reference,
            &req.idempotency_key,
            sender_id,
            None,
            req.amount_kobo,
            "NGN",
            "nip_transfer",
            &source_account.account_number,
            &source_account.bank_code,
            &req.dest_account_number,
            &req.dest_bank_code,
            req.narration.as_deref(),
            req.qr_code_id,
        )
        .await?;

        // 9. Audit log
        let _ = AuditRepository::log(
            db,
            Some(sender_id),
            "TRANSACTION_INITIATED",
            "transactions",
            Some(tx.id),
            Some(&json!({ "amount_kobo": req.amount_kobo, "reference": reference })),
            None,
            None,
            "success",
        ).await;

        // 10. Async: submit to NIBSS NIP (in production, do this in a background task/queue)
        // For now, we simulate a successful NIP call.
        Self::process_nip_async(db, tx.id, sender_id, req.amount_kobo, &session_id).await;

        Ok(Self::to_response(tx))
    }

    /// Called by webhook handler when NIBSS sends callback.
    pub async fn handle_webhook(
        db: &sqlx::PgPool,
        payload: NipWebhookPayload,
    ) -> Result<(), AppError> {
        let tx = TransactionRepository::find_by_reference(db, &payload.reference)
            .await?
            .ok_or(AppError::NotFound("Transaction not found".into()))?;

        let (status, failure_reason) = if payload.response_code == "00" {
            ("success", None)
        } else {
            ("failed", Some(payload.response_code.as_str()))
        };

        TransactionRepository::update_status(
            db,
            tx.id,
            status,
            failure_reason,
            Some(&payload.session_id),
            None,
        )
        .await?;

        if status == "success" {
            // Credit receiver wallet (if internal)
            // External NIP transfers: bank handles credit on their end
        } else {
            // Refund locked funds
            WalletRepository::release_lock(db, tx.sender_id, tx.amount_kobo).await?;
        }

        Ok(())
    }

    /// Simulate NIP processing (replace with queue/async task in production).
    async fn process_nip_async(
        db: &sqlx::PgPool,
        tx_id: Uuid,
        sender_id: Uuid,
        amount_kobo: i64,
        session_id: &str,
    ) {
        // Simulate success (in production, this comes via webhook)
        let _ = TransactionRepository::update_status(
            db, tx_id, "success", None, Some(session_id), None
        ).await;
        let _ = WalletRepository::debit_locked(db, sender_id, amount_kobo).await;
    }

    fn generate_reference() -> String {
        use chrono::Utc;
        use rand::distributions::Alphanumeric;
        use rand::Rng;
        let date = Utc::now().format("%Y%m%d");
        let suffix: String = rand::thread_rng()
            .sample_iter(&Alphanumeric)
            .take(12)
            .map(char::from)
            .collect::<String>()
            .to_uppercase();
        format!("SHAPPAY{}{}", date, suffix)
    }

    fn to_response(tx: crate::models::transaction::Transaction) -> TransactionResponse {
        TransactionResponse {
            id: tx.id,
            reference: tx.reference,
            amount_kobo: tx.amount_kobo,
            currency: tx.currency,
            transaction_type: tx.transaction_type,
            status: tx.status,
            source_account_number: tx.source_account_number,
            source_bank_code: tx.source_bank_code,
            dest_account_number: tx.dest_account_number,
            dest_bank_code: tx.dest_bank_code,
            narration: tx.narration,
            created_at: tx.created_at,
            completed_at: tx.completed_at,
        }
    }
}
