//! NIBSS NIP account name enquiry and fund transfer client.
//! In production, replace stub implementations with real NIBSS/NIP HTTP calls.

use reqwest::Client;
use serde::{Deserialize, Serialize};

use crate::config::app::AppConfig;
use crate::errors::app_error::AppError;

#[derive(Debug, Serialize)]
struct AccountEnquiryRequest<'a> {
    account_number: &'a str,
    destination_institution_code: &'a str,
}

#[derive(Debug, Deserialize)]
pub struct AccountEnquiryResponse {
    pub account_number: String,
    pub account_name: String,
    pub bank_code: String,
    pub bank_name: String,
    pub response_code: String,
}

#[derive(Debug, Serialize)]
struct NipTransferRequest<'a> {
    session_id: &'a str,
    source_account_number: &'a str,
    source_institution_code: &'a str,
    dest_account_number: &'a str,
    dest_institution_code: &'a str,
    amount: u64, // in kobo
    narration: &'a str,
}

#[derive(Debug, Deserialize)]
pub struct NipTransferResponse {
    pub session_id: String,
    pub response_code: String,
    pub response_message: String,
}

/// CBN bank sort code → human-readable bank name lookup table
pub fn bank_name_from_code(code: &str) -> &'static str {
    match code {
        "044" => "Access Bank",
        "063" => "Access Bank (Diamond)",
        "035A"| "035" => "ALAT by WEMA",
        "401" => "ASO Savings & Loans",
        "023" => "Citibank",
        "050" => "Ecobank",
        "562" => "Ekondo MFB",
        "040" => "Ecobank Nigeria",
        "084" => "Enterprise Bank",
        "070" => "Fidelity Bank",
        "011" => "First Bank of Nigeria",
        "214" => "First City Monument Bank",
        "058" => "Guaranty Trust Bank",
        "030" => "Heritage Bank",
        "301" => "Jaiz Bank",
        "082" => "Keystone Bank",
        "526" => "Parallex Bank",
        "311" => "Polaris Bank",
        "076" => "Polaris Bank (Skye)",
        "101" => "ProvidusBank",
        "221" => "Stanbic IBTC Bank",
        "068" => "Standard Chartered",
        "232" => "Sterling Bank",
        "100" => "Suntrust Bank",
        "032" => "Union Bank",
        "033" => "United Bank for Africa",
        "215" => "Unity Bank",
        "035B"| "035C" => "WEMA Bank",
        "057" => "Zenith Bank",
        "999992" | "000026" => "Opay",
        "000023" => "Kuda Bank",
        "000025" => "PalmPay",
        "090405" => "Moniepoint MFB",
        _ => "Unknown Bank",
    }
}

pub struct NibssService {
    client: Client,
    config: AppConfig,
}

impl NibssService {
    pub fn new(config: AppConfig) -> Self {
        Self {
            client: Client::new(),
            config,
        }
    }

    /// Resolve account name via NIBSS NIP Account Enquiry.
    pub async fn resolve_account(
        &self,
        account_number: &str,
        bank_code: &str,
    ) -> Result<AccountEnquiryResponse, AppError> {
        // ── Production: make real NIBSS NIP call ──────────────────────────
        // In a real deployment, call the NIBSS NIP or use Paystack's
        // /bank/resolve endpoint as fallback.
        //
        // For now: delegate to Paystack resolve (widely supported in NG fintechs)
        self.resolve_via_paystack(account_number, bank_code).await
    }

    async fn resolve_via_paystack(
        &self,
        account_number: &str,
        bank_code: &str,
    ) -> Result<AccountEnquiryResponse, AppError> {
        #[derive(Deserialize)]
        struct PaystackResponse {
            status: bool,
            data: Option<PaystackData>,
            message: String,
        }
        #[derive(Deserialize)]
        struct PaystackData {
            account_number: String,
            account_name: String,
        }

        if self.config.paystack_secret_key.is_empty() {
            // Dev stub — return a mock response
            return Ok(AccountEnquiryResponse {
                account_number: account_number.to_string(),
                account_name: "TEST ACCOUNT NAME".to_string(),
                bank_code: bank_code.to_string(),
                bank_name: bank_name_from_code(bank_code).to_string(),
                response_code: "00".to_string(),
            });
        }

        let url = format!(
            "https://api.paystack.co/bank/resolve?account_number={}&bank_code={}",
            account_number, bank_code
        );
        let res = self
            .client
            .get(&url)
            .header(
                "Authorization",
                format!("Bearer {}", self.config.paystack_secret_key),
            )
            .send()
            .await
            .map_err(|e| AppError::ExternalApi(format!("Paystack request failed: {}", e)))?;

        let body: PaystackResponse = res
            .json()
            .await
            .map_err(|e| AppError::ExternalApi(format!("Paystack JSON parse failed: {}", e)))?;

        if !body.status {
            return Err(AppError::NotFound(format!(
                "Account not found: {}",
                body.message
            )));
        }

        let data = body.data.ok_or(AppError::ExternalApi("No data from Paystack".into()))?;
        Ok(AccountEnquiryResponse {
            account_number: data.account_number,
            account_name: data.account_name,
            bank_code: bank_code.to_string(),
            bank_name: bank_name_from_code(bank_code).to_string(),
            response_code: "00".to_string(),
        })
    }

    /// Generate NIP session ID (CBN format: YYYYMMDDHHMMSS + institution code + 6 random digits)
    pub fn generate_session_id(&self) -> String {
        use chrono::Utc;
        use rand::Rng;
        let now = Utc::now().format("%Y%m%d%H%M%S");
        let rand_suffix: u32 = rand::thread_rng().gen_range(100_000..999_999);
        format!("{}{}{}", now, self.config.nibss_institution_code, rand_suffix)
    }
}
