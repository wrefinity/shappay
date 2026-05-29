use serde::{Deserialize, Serialize};
use crate::models::kyc::DocumentType;

#[derive(Debug, Deserialize)]
pub struct SubmitBvnRequest {
    pub bvn: String,
    /// Date of birth (YYYY-MM-DD) — required by NIBSS for BVN verification
    pub date_of_birth: String,
}

#[derive(Debug, Deserialize)]
pub struct SubmitNinRequest {
    pub nin: String,
}

#[derive(Debug, Deserialize)]
pub struct SubmitDocumentRequest {
    pub document_type: DocumentType,
    pub document_url: String,
}

#[derive(Debug, Serialize)]
pub struct KycStatusResponse {
    pub kyc_level: String,
    pub bvn_verified: bool,
    pub nin_verified: bool,
    pub document_status: String,
    pub daily_limit_kobo: u64,
    pub balance_limit_kobo: u64,
}
