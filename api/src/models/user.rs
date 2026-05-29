use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct User {
    pub id: Uuid,
    pub email: String,
    pub phone: String,
    pub first_name: String,
    pub last_name: String,
    #[serde(skip_serializing)]
    pub password_hash: String,
    #[serde(skip_serializing)]
    pub pin_hash: Option<String>,
    pub role: UserRole,
    pub status: UserStatus,
    #[serde(skip_serializing)]
    pub totp_secret: Option<String>,
    pub totp_enabled: bool,
    pub kyc_level: KycLevel,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, PartialEq)]
#[sqlx(type_name = "user_role", rename_all = "lowercase")]
#[serde(rename_all = "lowercase")]
pub enum UserRole {
    Customer,
    Merchant,
    Admin,
    SuperAdmin,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, PartialEq)]
#[sqlx(type_name = "user_status", rename_all = "lowercase")]
#[serde(rename_all = "lowercase")]
pub enum UserStatus {
    Active,
    Suspended,
    Deactivated,
    PendingVerification,
}

/// CBN KYC tiers (Tiered KYC policy - CBN circular)
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, PartialEq)]
#[sqlx(type_name = "kyc_level", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum KycLevel {
    /// Tier 1: Phone + BVN only — max ₦50,000 balance, ₦20,000 daily tx
    Tier1,
    /// Tier 2: NIN/Passport + address — max ₦300,000 balance, ₦100,000 daily tx
    Tier2,
    /// Tier 3: Full KYC — unlimited (subject to AML)
    Tier3,
}
