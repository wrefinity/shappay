use chrono::{DateTime, Utc};
use bigdecimal::BigDecimal;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Wallet {
    pub id: Uuid,
    pub user_id: Uuid,
    /// Balance in **kobo** (1 NGN = 100 kobo)
    pub balance_kobo: i64,
    /// Funds reserved/locked for pending transactions
    pub locked_balance_kobo: i64,
    pub currency: String, // "NGN"
    pub is_frozen: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Wallet {
    pub fn available_balance_kobo(&self) -> i64 {
        self.balance_kobo - self.locked_balance_kobo
    }
}
