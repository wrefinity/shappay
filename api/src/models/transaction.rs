use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Transaction {
    pub id: Uuid,
    /// Globally unique reference (NIP format: YYYYMMDD + 12-char alphanum)
    pub reference: String,
    /// Idempotency key from client
    pub idempotency_key: String,
    pub sender_id: Uuid,
    pub receiver_id: Option<Uuid>,
    /// Amount in kobo
    pub amount_kobo: i64,
    pub currency: String,                 // "NGN"
    pub transaction_type: TransactionType,
    pub status: TransactionStatus,
    pub source_account_number: String,
    pub source_bank_code: String,
    pub dest_account_number: String,
    pub dest_bank_code: String,
    pub narration: Option<String>,
    /// QR code that initiated this transaction (if applicable)
    pub qr_code_id: Option<Uuid>,
    /// NIP session ID from NIBSS
    pub nip_session_id: Option<String>,
    /// NIBSS response metadata
    pub gateway_metadata: Option<Value>,
    /// Failure reason (if status = Failed)
    pub failure_reason: Option<String>,
    pub reversed_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, PartialEq)]
#[sqlx(type_name = "transaction_type", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum TransactionType {
    NipTransfer,      // NIP (Interbank)
    WalletTransfer,   // Internal wallet-to-wallet
    WalletFunding,    // External → wallet
    WalletWithdrawal, // Wallet → external
    QrPayment,        // Initiated via QR scan
    Reversal,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, PartialEq)]
#[sqlx(type_name = "transaction_status", rename_all = "lowercase")]
#[serde(rename_all = "lowercase")]
pub enum TransactionStatus {
    Pending,
    Processing,
    Success,
    Failed,
    Reversed,
    Disputed,
}
