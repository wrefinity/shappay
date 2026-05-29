use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize)]
pub struct WalletResponse {
    pub balance_kobo: i64,
    pub locked_balance_kobo: i64,
    pub available_balance_kobo: i64,
    pub currency: String,
    pub is_frozen: bool,
}

#[derive(Debug, Deserialize)]
pub struct FundWalletRequest {
    pub amount_kobo: i64,
    pub payment_reference: String,  // from payment gateway (Paystack etc.)
}

#[derive(Debug, Deserialize)]
pub struct WithdrawRequest {
    pub amount_kobo: i64,
    pub dest_account_number: String,
    pub dest_bank_code: String,
    pub pin: String,
    pub idempotency_key: String,
}
