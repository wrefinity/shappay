use chrono::{DateTime, Utc};
use sqlx::{FromRow};
use serde::{Serialize, Deserialize};
use uuid::Uuid;

#[derive(FromRow, Serialize, Deserialize)]
pub struct Token {
    pub id: Uuid,
    pub token: String,
    pub email: String,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub is_revoked: bool,
    pub is_used: bool,
}