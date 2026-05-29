use serde::{Deserialize, Serialize};

// ── Email Verification (Send Token) ───────────────────────────────────────
#[derive(Debug, Deserialize)]
pub struct SendVerificationEmailRequest {
    pub email: String,
}

// ── Registration (Verify Token) ───────────────────────────────────────────
#[derive(Debug, Deserialize)]
pub struct RegisterWithTokenRequest {
    pub email: String,
    pub token: String,
    pub phone: String,
    pub first_name: String,
    pub last_name: String,
    pub password: String,
}
