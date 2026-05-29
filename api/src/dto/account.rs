use serde::{Deserialize, Serialize};
use uuid::Uuid;

// ── Link Account ──────────────────────────────────────────────────────────
#[derive(Debug, Deserialize)]
pub struct LinkAccountRequest {
    /// 10-digit NUBAN account number
    pub account_number: String,
    /// 3-digit CBN bank sort code
    pub bank_code: String,
    pub set_as_primary: Option<bool>,
}

// ── Account Name Lookup ───────────────────────────────────────────────────
#[derive(Debug, Deserialize)]
pub struct AccountNameLookupRequest {
    pub account_number: String,
    pub bank_code: String,
}

#[derive(Debug, Serialize)]
pub struct AccountNameResponse {
    pub account_number: String,
    pub account_name: String,
    pub bank_code: String,
    pub bank_name: String,
}

// ── Account Response ──────────────────────────────────────────────────────
#[derive(Debug, Serialize)]
pub struct AccountResponse {
    pub id: Uuid,
    pub account_number: String,
    pub account_name: String,
    pub bank_code: String,
    pub bank_name: String,
    pub is_primary: bool,
    pub is_verified: bool,
}
