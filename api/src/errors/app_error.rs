use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;
use thiserror::Error;

use super::codes;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("Validation failed: {0}")]
    Validation(String),

    #[error("Unauthenticated")]
    Unauthenticated,

    #[error("Forbidden: {0}")]
    Forbidden(String),

    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Conflict: {0}")]
    Conflict(String),

    #[error("Rate limit exceeded")]
    RateLimited,

    #[error("Idempotency conflict")]
    IdempotencyConflict,

    // Financial
    #[error("Insufficient funds")]
    InsufficientFunds,

    #[error("Daily transaction limit exceeded")]
    DailyLimitExceeded,

    #[error("Single transaction limit exceeded")]
    TransactionLimitExceeded,

    #[error("Invalid transaction PIN")]
    InvalidPin,

    #[error("Account is frozen")]
    AccountFrozen,

    #[error("Duplicate transaction")]
    DuplicateTransaction,

    // NQR
    #[error("QR payload is invalid")]
    QrInvalid,

    #[error("QR code has expired")]
    QrExpired,

    #[error("QR CRC verification failed")]
    QrCrcMismatch,

    #[error("QR payload format error: {0}")]
    QrPayloadFormat(String),

    // KYC
    #[error("KYC verification required")]
    KycUnverified,

    #[error("BVN mismatch")]
    BvnMismatch,

    // Infrastructure
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("Redis error: {0}")]
    Redis(#[from] redis::RedisError),

    #[error("External API error: {0}")]
    ExternalApi(String),

    #[error("Internal server error")]
    Internal(#[from] anyhow::Error),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, code, message) = match &self {
            AppError::Validation(msg) => (StatusCode::UNPROCESSABLE_ENTITY, codes::ERR_VALIDATION, msg.clone()),
            AppError::Unauthenticated => (StatusCode::UNAUTHORIZED, codes::ERR_UNAUTHENTICATED, self.to_string()),
            AppError::Forbidden(msg) => (StatusCode::FORBIDDEN, codes::ERR_FORBIDDEN, msg.clone()),
            AppError::NotFound(msg) => (StatusCode::NOT_FOUND, codes::ERR_NOT_FOUND, msg.clone()),
            AppError::Conflict(msg) => (StatusCode::CONFLICT, codes::ERR_CONFLICT, msg.clone()),
            AppError::RateLimited => (StatusCode::TOO_MANY_REQUESTS, codes::ERR_RATE_LIMITED, self.to_string()),
            AppError::IdempotencyConflict => (StatusCode::CONFLICT, codes::ERR_IDEMPOTENCY_CONFLICT, self.to_string()),
            AppError::InsufficientFunds => (StatusCode::UNPROCESSABLE_ENTITY, codes::ERR_INSUFFICIENT_FUNDS, self.to_string()),
            AppError::DailyLimitExceeded => (StatusCode::UNPROCESSABLE_ENTITY, codes::ERR_DAILY_LIMIT_EXCEEDED, self.to_string()),
            AppError::TransactionLimitExceeded => (StatusCode::UNPROCESSABLE_ENTITY, codes::ERR_TRANSACTION_LIMIT_EXCEEDED, self.to_string()),
            AppError::InvalidPin => (StatusCode::UNPROCESSABLE_ENTITY, codes::ERR_INVALID_PIN, self.to_string()),
            AppError::AccountFrozen => (StatusCode::FORBIDDEN, codes::ERR_ACCOUNT_FROZEN, self.to_string()),
            AppError::DuplicateTransaction => (StatusCode::CONFLICT, codes::ERR_DUPLICATE_TRANSACTION, self.to_string()),
            AppError::QrInvalid => (StatusCode::BAD_REQUEST, codes::ERR_QR_INVALID, self.to_string()),
            AppError::QrExpired => (StatusCode::BAD_REQUEST, codes::ERR_QR_EXPIRED, self.to_string()),
            AppError::QrCrcMismatch => (StatusCode::BAD_REQUEST, codes::ERR_QR_CRC_MISMATCH, self.to_string()),
            AppError::QrPayloadFormat(msg) => (StatusCode::BAD_REQUEST, codes::ERR_QR_PAYLOAD_FORMAT, msg.clone()),
            AppError::KycUnverified => (StatusCode::FORBIDDEN, codes::ERR_KYC_UNVERIFIED, self.to_string()),
            AppError::BvnMismatch => (StatusCode::UNPROCESSABLE_ENTITY, codes::ERR_BVN_MISMATCH, self.to_string()),
            AppError::Database(e) => {
                tracing::error!(error = %e, "Database error");
                (StatusCode::INTERNAL_SERVER_ERROR, codes::ERR_INTERNAL, "A database error occurred".to_string())
            }
            AppError::Redis(e) => {
                tracing::error!(error = %e, "Redis error");
                (StatusCode::INTERNAL_SERVER_ERROR, codes::ERR_INTERNAL, "Cache error occurred".to_string())
            }
            AppError::ExternalApi(msg) => {
                tracing::error!(error = %msg, "External API error");
                (StatusCode::BAD_GATEWAY, codes::ERR_INTERNAL, msg.clone())
            }
            AppError::Internal(e) => {
                tracing::error!(error = %e, "Internal error");
                (StatusCode::INTERNAL_SERVER_ERROR, codes::ERR_INTERNAL, "An internal error occurred".to_string())
            }
        };

        let body = Json(json!({
            "success": false,
            "error": {
                "code": code,
                "message": message,
            }
        }));

        (status, body).into_response()
    }
}
