use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

// ── Register ──────────────────────────────────────────────────────────────
#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    pub email: String,
    pub phone: String,
    pub first_name: String,
    pub last_name: String,
    pub password: String,
}

// ── Login ─────────────────────────────────────────────────────────────────
#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    /// Email or phone
    pub identifier: String,
    pub password: String,
    /// TOTP code (required if 2FA enabled)
    pub totp_code: Option<String>,
}

// ── Token Response ────────────────────────────────────────────────────────
#[derive(Debug, Serialize)]
pub struct TokenResponse {
    pub access_token: String,
    pub refresh_token: String,
    pub token_type: String,
    pub expires_in: u64,
}

// ── Refresh ───────────────────────────────────────────────────────────────
#[derive(Debug, Deserialize)]
pub struct RefreshRequest {
    pub refresh_token: String,
}

// ── Set PIN ───────────────────────────────────────────────────────────────
#[derive(Debug, Deserialize)]
pub struct SetPinRequest {
    pub pin: String,
    pub confirm_pin: String,
    pub password: String,   // current password required for PIN setup
}

// ── Change Password ───────────────────────────────────────────────────────
#[derive(Debug, Deserialize)]
pub struct ChangePasswordRequest {
    pub current_password: String,
    pub new_password: String,
}

// ── Enable 2FA ────────────────────────────────────────────────────────────
#[derive(Debug, Serialize)]
pub struct TotpSetupResponse {
    pub totp_secret: String,
    pub totp_uri: String,
    pub qr_image_base64: String,
}

#[derive(Debug, Deserialize)]
pub struct VerifyTotpRequest {
    pub totp_code: String,
}
