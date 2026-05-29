use std::env;
use anyhow::{Context, Result};
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct AppConfig {
    // App
    pub app_env: String,
    pub app_port: u16,
    pub app_url: String,

    // Database
    pub database_url: String,
    pub database_max_connections: u32,
    pub database_min_connections: u32,

    // Redis
    pub redis_url: String,

    // JWT
    pub jwt_access_secret: String,
    pub jwt_refresh_secret: String,
    pub jwt_access_expiry_secs: u64,
    pub jwt_refresh_expiry_secs: u64,

    // PIN encryption
    pub pin_encryption_key: String,

    // NQR / QR
    pub qr_hmac_secret: String,
    pub qr_static_ttl_secs: u64,
    pub qr_dynamic_ttl_secs: u64,
    pub nqr_merchant_guid: String,
    pub nqr_country_code: String,
    pub nqr_currency_code: String,

    // NIBSS
    pub nibss_base_url: String,
    pub nibss_api_key: String,
    pub nibss_institution_code: String,

    // Paystack (fallback)
    pub paystack_secret_key: String,

    // CBN compliance
    pub cbn_merchant_category_code: String,
    pub cbn_max_transaction_amount_kobo: u64,
    pub cbn_daily_limit_kobo: u64,
}

impl AppConfig {
    pub fn from_env() -> Result<Self> {
        Ok(AppConfig {
            app_env: env_str("APP_ENV", "development"),
            app_port: env_parse("APP_PORT", 8080)?,
            app_url: env_str("APP_URL", "http://localhost:8080"),

            database_url: env_required("DATABASE_URL")?,
            database_max_connections: env_parse("DATABASE_MAX_CONNECTIONS", 20)?,
            database_min_connections: env_parse("DATABASE_MIN_CONNECTIONS", 2)?,

            redis_url: env_required("REDIS_URL")?,

            jwt_access_secret: env_required("JWT_ACCESS_SECRET")?,
            jwt_refresh_secret: env_required("JWT_REFRESH_SECRET")?,
            jwt_access_expiry_secs: env_parse("JWT_ACCESS_EXPIRY_SECS", 900)?,
            jwt_refresh_expiry_secs: env_parse("JWT_REFRESH_EXPIRY_SECS", 604800)?,

            pin_encryption_key: env_required("PIN_ENCRYPTION_KEY")?,

            qr_hmac_secret: env_required("QR_HMAC_SECRET")?,
            qr_static_ttl_secs: env_parse("QR_STATIC_TTL_SECS", 0)?,
            qr_dynamic_ttl_secs: env_parse("QR_DYNAMIC_TTL_SECS", 300)?,
            nqr_merchant_guid: env_str("NQR_MERCHANT_GUID", "com.shappay.ng"),
            nqr_country_code: env_str("NQR_COUNTRY_CODE", "NG"),
            nqr_currency_code: env_str("NQR_CURRENCY_CODE", "566"),

            nibss_base_url: env_str("NIBSS_BASE_URL", "https://nip.nibss-plc.com.ng"),
            nibss_api_key: env_str("NIBSS_API_KEY", ""),
            nibss_institution_code: env_str("NIBSS_INSTITUTION_CODE", "999999"),

            paystack_secret_key: env_str("PAYSTACK_SECRET_KEY", ""),

            cbn_merchant_category_code: env_str("CBN_MERCHANT_CATEGORY_CODE", "6012"),
            cbn_max_transaction_amount_kobo: env_parse("CBN_MAX_TRANSACTION_AMOUNT_KOBO", 500_000_000)?,
            cbn_daily_limit_kobo: env_parse("CBN_DAILY_LIMIT_KOBO", 10_000_000_000)?,
        })
    }

    pub fn is_production(&self) -> bool {
        self.app_env == "production"
    }
}

fn env_required(key: &str) -> Result<String> {
    env::var(key).with_context(|| format!("Missing required env var: {}", key))
}

fn env_str(key: &str, default: &str) -> String {
    env::var(key).unwrap_or_else(|_| default.to_string())
}

fn env_parse<T: std::str::FromStr>(key: &str, default: T) -> Result<T>
where
    T::Err: std::fmt::Display,
{
    match env::var(key) {
        Ok(val) => val
            .parse::<T>()
            .map_err(|e| anyhow::anyhow!("Invalid value for {}: {}", key, e)),
        Err(_) => Ok(default),
    }
}
