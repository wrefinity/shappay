use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

use crate::models::transaction::{TransactionStatus, TransactionType};

// ── Initiate Transfer ─────────────────────────────────────────────────────
#[derive(Debug, Deserialize)]
pub struct InitiateTransferRequest {
    /// Client-generated UUID — required for idempotency
    pub idempotency_key: String,
    pub source_account_id: Uuid,
    pub dest_account_number: String,
    pub dest_bank_code: String,
    /// Amount in **kobo**
    pub amount_kobo: i64,
    pub narration: Option<String>,
    /// 6-digit transaction PIN
    pub pin: String,
    /// QR code that was scanned (if applicable)
    pub qr_code_id: Option<Uuid>,
}

// ── Wallet-to-Wallet Transfer ─────────────────────────────────────────────
#[derive(Debug, Deserialize)]
pub struct WalletTransferRequest {
    pub idempotency_key: String,
    pub recipient_phone_or_email: String,
    pub amount_kobo: i64,
    pub narration: Option<String>,
    pub pin: String,
}

// ── Transaction Response ──────────────────────────────────────────────────
#[derive(Debug, Serialize)]
pub struct TransactionResponse {
    pub id: Uuid,
    pub reference: String,
    pub amount_kobo: i64,
    pub currency: String,
    pub transaction_type: TransactionType,
    pub status: TransactionStatus,
    pub source_account_number: String,
    pub source_bank_code: String,
    pub dest_account_number: String,
    pub dest_bank_code: String,
    pub narration: Option<String>,
    pub created_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
}

// ── Webhook from NIBSS / gateway ──────────────────────────────────────────
#[derive(Debug, Deserialize)]
pub struct NipWebhookPayload {
    pub session_id: String,
    pub reference: String,
    pub status: String,     // "00" = success, others = failure
    pub response_code: String,
    pub narration: Option<String>,
}
