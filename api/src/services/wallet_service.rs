use uuid::Uuid;
use crate::config::app::AppConfig;
use crate::dto::wallet::*;
use crate::errors::app_error::AppError;
use crate::repositories::wallet_repository::WalletRepository;

pub struct WalletService;

impl WalletService {
    pub async fn get_balance(
        db: &sqlx::PgPool,
        user_id: Uuid,
    ) -> Result<WalletResponse, AppError> {
        let wallet = WalletRepository::find_by_user(db, user_id)
            .await?
            .ok_or(AppError::NotFound("Wallet not found".into()))?;

        Ok(WalletResponse {
            balance_kobo: wallet.balance_kobo,
            locked_balance_kobo: wallet.locked_balance_kobo,
            available_balance_kobo: wallet.available_balance_kobo(),
            currency: wallet.currency,
            is_frozen: wallet.is_frozen,
        })
    }
}
