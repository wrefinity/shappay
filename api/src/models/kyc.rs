use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct KycRecord {
    pub id: Uuid,
    pub user_id: Uuid,
    pub bvn: Option<String>,
    pub nin: Option<String>,
    pub bvn_verified: bool,
    pub nin_verified: bool,
    pub document_type: Option<DocumentType>,
    pub document_url: Option<String>,
    pub document_status: KycDocumentStatus,
    /// Face-match score (0–100)
    pub liveness_score: Option<i16>,
    pub reviewer_id: Option<Uuid>,
    pub rejection_reason: Option<String>,
    pub submitted_at: Option<DateTime<Utc>>,
    pub verified_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, PartialEq)]
#[sqlx(type_name = "document_type", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum DocumentType {
    NationalId,
    InternationalPassport,
    DriversLicense,
    VotersCard,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, PartialEq)]
#[sqlx(type_name = "kyc_document_status", rename_all = "lowercase")]
#[serde(rename_all = "lowercase")]
pub enum KycDocumentStatus {
    NotSubmitted,
    Pending,
    Approved,
    Rejected,
}
