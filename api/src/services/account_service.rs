use uuid::Uuid;

use crate::config::app::AppConfig;
use crate::dto::account::*;
use crate::errors::app_error::AppError;
use crate::repositories::account_repository::AccountRepository;
use crate::services::nibss_service::NibssService;
use crate::utils::validators::{validate_account_number, validate_bank_code};

pub struct AccountService;

impl AccountService {
    pub async fn link_account(
        db: &sqlx::PgPool,
        config: &AppConfig,
        user_id: Uuid,
        req: LinkAccountRequest,
    ) -> Result<AccountResponse, AppError> {
        validate_account_number(&req.account_number)?;
        validate_bank_code(&req.bank_code)?;

        // Check duplicate
        if AccountRepository::account_exists(db, user_id, &req.account_number, &req.bank_code)
            .await?
        {
            return Err(AppError::Conflict("Account already linked".into()));
        }

        // Resolve account name via NIBSS
        let nibss = NibssService::new(config.clone());
        let resolved = nibss
            .resolve_account(&req.account_number, &req.bank_code)
            .await?;

        // Check if user has any accounts (first one is primary)
        let existing = AccountRepository::find_by_user(db, user_id).await?;
        let is_primary = existing.is_empty() || req.set_as_primary.unwrap_or(false);

        let account = AccountRepository::create(
            db,
            user_id,
            &req.bank_code,
            &resolved.bank_name,
            &req.account_number,
            &resolved.account_name,
            is_primary,
        )
        .await?;

        // If setting as primary, update all others
        if is_primary && !existing.is_empty() {
            AccountRepository::set_primary(db, user_id, account.id).await?;
        }

        Ok(AccountResponse {
            id: account.id,
            account_number: account.account_number,
            account_name: account.account_name,
            bank_code: account.bank_code,
            bank_name: account.bank_name,
            is_primary: account.is_primary,
            is_verified: account.is_verified,
        })
    }

    pub async fn resolve_account_name(
        config: &AppConfig,
        req: AccountNameLookupRequest,
    ) -> Result<AccountNameResponse, AppError> {
        validate_account_number(&req.account_number)?;
        validate_bank_code(&req.bank_code)?;

        let nibss = NibssService::new(config.clone());
        let resolved = nibss.resolve_account(&req.account_number, &req.bank_code).await?;

        Ok(AccountNameResponse {
            account_number: resolved.account_number,
            account_name: resolved.account_name,
            bank_code: resolved.bank_code,
            bank_name: resolved.bank_name,
        })
    }

    pub async fn list_accounts(
        db: &sqlx::PgPool,
        user_id: Uuid,
    ) -> Result<Vec<AccountResponse>, AppError> {
        let accounts = AccountRepository::find_by_user(db, user_id).await?;
        Ok(accounts.into_iter().map(|a| AccountResponse {
            id: a.id,
            account_number: a.account_number,
            account_name: a.account_name,
            bank_code: a.bank_code,
            bank_name: a.bank_name,
            is_primary: a.is_primary,
            is_verified: a.is_verified,
        }).collect())
    }
}
