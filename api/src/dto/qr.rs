use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

use crate::models::qr_code::QrType;

// ── Generate Static QR ────────────────────────────────────────────────────
#[derive(Debug, Deserialize)]
pub struct GenerateStaticQrRequest {
    /// Which linked account to attach this QR to
    pub account_id: Uuid,
    pub merchant_name: Option<String>,  // defaults to user full name
    pub merchant_city: Option<String>,  // defaults to "Nigeria"
}

// ── Generate Dynamic QR ───────────────────────────────────────────────────
#[derive(Debug, Deserialize)]
pub struct GenerateDynamicQrRequest {
    pub account_id: Uuid,
    /// Amount in **kobo**
    pub amount_kobo: i64,
    pub narration: Option<String>,
    pub merchant_name: Option<String>,
    pub merchant_city: Option<String>,
}

// ── Scan / Decode QR ─────────────────────────────────────────────────────
#[derive(Debug, Deserialize)]
pub struct ScanQrRequest {
    /// Raw NQR payload string from camera
    pub raw_payload: String,
}

// ── QR Response ───────────────────────────────────────────────────────────
#[derive(Debug, Serialize)]
pub struct QrResponse {
    pub id: Uuid,
    pub qr_type: QrType,
    pub payload: String,
    /// PNG as base64
    pub image_base64: String,
    pub amount_kobo: Option<i64>,
    pub narration: Option<String>,
    pub expires_at: Option<DateTime<Utc>>,
}

// ── Scan Result (account details shown to payer) ──────────────────────────
#[derive(Debug, Serialize)]
pub struct QrScanResponse {
    pub account_number: String,
    pub account_name: String,
    pub bank_code: String,
    pub bank_name: String,
    pub merchant_name: String,
    pub merchant_city: String,
    pub is_dynamic: bool,
    /// Pre-filled amount in kobo (dynamic QR only)
    pub amount_kobo: Option<i64>,
    pub narration: Option<String>,
    pub reference_label: Option<String>,
}
