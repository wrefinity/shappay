use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// NQR QR code record per CBN NQR specification
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct QrCode {
    pub id: Uuid,
    pub user_id: Uuid,
    pub account_id: Uuid,
    /// QR type per NQR spec
    pub qr_type: QrType,
    /// The raw NQR EMV payload string (TLV encoded)
    pub payload: String,
    /// PNG image as base64 (cached)
    pub image_base64: Option<String>,
    /// For dynamic QR: amount in kobo
    pub amount_kobo: Option<i64>,
    /// For dynamic QR: narration/purpose
    pub narration: Option<String>,
    pub is_active: bool,
    pub expires_at: Option<DateTime<Utc>>,
    pub scan_count: i32,
    pub created_at: DateTime<Utc>,
}

/// NQR Point of Initiation Method
/// 11 = Static QR (reusable, amount entered by payer)
/// 12 = Dynamic QR (single-use, amount pre-set)
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, PartialEq)]
#[sqlx(type_name = "qr_type", rename_all = "lowercase")]
#[serde(rename_all = "lowercase")]
pub enum QrType {
    Static,
    Dynamic,
}
