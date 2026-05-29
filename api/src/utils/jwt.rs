use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::errors::app_error::AppError;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub sub: String,    // user_id (UUID string)
    pub role: String,
    pub token_type: TokenType,
    pub jti: String,    // JWT ID — used for Redis blocklist
    pub iat: i64,
    pub exp: i64,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum TokenType {
    Access,
    Refresh,
}

pub fn issue_access_token(
    user_id: Uuid,
    role: &str,
    secret: &str,
    expiry_secs: u64,
) -> Result<(String, String), AppError> {
    let jti = Uuid::new_v4().to_string();
    let now = Utc::now();
    let claims = Claims {
        sub: user_id.to_string(),
        role: role.to_string(),
        token_type: TokenType::Access,
        jti: jti.clone(),
        iat: now.timestamp(),
        exp: (now + Duration::seconds(expiry_secs as i64)).timestamp(),
    };
    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|e| AppError::Internal(anyhow::anyhow!("JWT sign failed: {}", e)))?;
    Ok((token, jti))
}

pub fn issue_refresh_token(
    user_id: Uuid,
    role: &str,
    secret: &str,
    expiry_secs: u64,
) -> Result<(String, String), AppError> {
    let jti = Uuid::new_v4().to_string();
    let now = Utc::now();
    let claims = Claims {
        sub: user_id.to_string(),
        role: role.to_string(),
        token_type: TokenType::Refresh,
        jti: jti.clone(),
        iat: now.timestamp(),
        exp: (now + Duration::seconds(expiry_secs as i64)).timestamp(),
    };
    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|e| AppError::Internal(anyhow::anyhow!("JWT sign failed: {}", e)))?;
    Ok((token, jti))
}

pub fn verify_token(token: &str, secret: &str) -> Result<Claims, AppError> {
    let mut validation = Validation::default();
    validation.validate_exp = true;
    decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &validation,
    )
    .map(|data| data.claims)
    .map_err(|e| match e.kind() {
        jsonwebtoken::errors::ErrorKind::ExpiredSignature => AppError::Unauthenticated,
        _ => AppError::Unauthenticated,
    })
}
