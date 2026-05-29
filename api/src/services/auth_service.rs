use std::sync::Arc;
use uuid::Uuid;

use crate::config::app::AppConfig;
use crate::config::redis::RedisPool;
use crate::dto::auth::*;
use crate::dto::user::UserResponse;
use crate::errors::app_error::AppError;
use crate::models::user::{UserRole, UserStatus};
use crate::repositories::user_repository::UserRepository;
use crate::repositories::wallet_repository::WalletRepository;
use crate::utils::{crypto, jwt};

pub struct AuthService;

impl AuthService {
    pub async fn send_verification_email(
        db: &sqlx::PgPool,
        req: crate::dto::verification::SendVerificationEmailRequest,
    ) -> Result<(), AppError> {
        // Check uniqueness
        if UserRepository::email_exists(db, &req.email).await? {
            return Err(AppError::Conflict("Email already registered".into()));
        }

        // Generate 6-digit OTP token
        use rand::Rng;
        let token: String = (0..6)
            .map(|_| rand::thread_rng().gen_range(0..10).to_string())
            .collect();

        // Save token to database
        crate::repositories::token_repository::TokenRepository::create(db, &token, &req.email).await?;

        // In production, send this via email service (e.g., SendGrid/AWS SES)
        // For development, we'll log it
        tracing::info!("Verification token for {}: {}", req.email, token);

        Ok(())
    }

    pub async fn register_with_token(
        db: &sqlx::PgPool,
        _config: &AppConfig,
        req: crate::dto::verification::RegisterWithTokenRequest,
    ) -> Result<UserResponse, AppError> {
        use crate::utils::validators::{normalize_phone, validate_phone};
        use chrono::Utc;

        // Verify token
        let token_record = crate::repositories::token_repository::TokenRepository::find_by_token(db, &req.token)
            .await?
            .ok_or(AppError::Validation("Invalid or expired token".into()))?;

        if token_record.email != req.email || token_record.is_revoked || token_record.is_used || token_record.expires_at < Utc::now() {
            return Err(AppError::Validation("Invalid or expired token".into()));
        }

        // Normalize phone
        let phone = normalize_phone(&req.phone);
        validate_phone(&phone)?;

        // Check uniqueness again just in case
        if UserRepository::email_exists(db, &req.email).await? {
            return Err(AppError::Conflict("Email already registered".into()));
        }
        if UserRepository::phone_exists(db, &phone).await? {
            return Err(AppError::Conflict("Phone already registered".into()));
        }

        // Hash password
        let password_hash = crypto::hash_password(&req.password)?;

        // Create user
        let user = UserRepository::create(
            db,
            &req.email,
            &phone,
            &req.first_name,
            &req.last_name,
            &password_hash,
        )
        .await?;

        // Create wallet
        WalletRepository::create(db, user.id).await?;

        // Mark token as used
        crate::repositories::token_repository::TokenRepository::mark_as_used(db, token_record.id).await?;

        Ok(UserResponse {
            id: user.id,
            email: user.email,
            phone: user.phone,
            first_name: user.first_name,
            last_name: user.last_name,
            role: user.role,
            status: user.status,
            kyc_level: user.kyc_level,
            totp_enabled: user.totp_enabled,
            created_at: user.created_at,
        })
    }

    pub async fn login(
        db: &sqlx::PgPool,
        redis: &mut RedisPool,
        config: &AppConfig,
        req: LoginRequest,
    ) -> Result<TokenResponse, AppError> {
        // Find user by email or phone
        let user = if req.identifier.contains('@') {
            UserRepository::find_by_email(db, &req.identifier).await?
        } else {
            let phone = crate::utils::validators::normalize_phone(&req.identifier);
            UserRepository::find_by_phone(db, &phone).await?
        }
        .ok_or(AppError::Unauthenticated)?;

        // Check account status
        if user.status == UserStatus::Suspended || user.status == UserStatus::Deactivated {
            return Err(AppError::Forbidden("Account is not active".into()));
        }

        // Verify password
        if !crypto::verify_password(&req.password, &user.password_hash)? {
            return Err(AppError::Unauthenticated);
        }

        // Check 2FA if enabled
        if user.totp_enabled {
            let code = req.totp_code.ok_or(AppError::Validation(
                "TOTP code required for 2FA-enabled accounts".into(),
            ))?;
            let secret = user.totp_secret.as_deref().unwrap_or("");
            Self::verify_totp(secret, &code)?;
        }

        // Issue tokens
        let role_str = format!("{:?}", user.role).to_lowercase();
        let (access_token, _) = jwt::issue_access_token(
            user.id,
            &role_str,
            &config.jwt_access_secret,
            config.jwt_access_expiry_secs,
        )?;
        let (refresh_token, _) = jwt::issue_refresh_token(
            user.id,
            &role_str,
            &config.jwt_refresh_secret,
            config.jwt_refresh_expiry_secs,
        )?;

        Ok(TokenResponse {
            access_token,
            refresh_token,
            token_type: "Bearer".into(),
            expires_in: config.jwt_access_expiry_secs,
        })
    }

    pub async fn refresh(
        db: &sqlx::PgPool,
        config: &AppConfig,
        req: RefreshRequest,
    ) -> Result<TokenResponse, AppError> {
        let claims = jwt::verify_token(&req.refresh_token, &config.jwt_refresh_secret)?;

        if claims.token_type != jwt::TokenType::Refresh {
            return Err(AppError::Unauthenticated);
        }

        let user_id = Uuid::parse_str(&claims.sub)
            .map_err(|_| AppError::Unauthenticated)?;

        let user = UserRepository::find_by_id(db, user_id)
            .await?
            .ok_or(AppError::Unauthenticated)?;

        let (access_token, _) = jwt::issue_access_token(
            user.id,
            &claims.role,
            &config.jwt_access_secret,
            config.jwt_access_expiry_secs,
        )?;
        let (refresh_token, _) = jwt::issue_refresh_token(
            user.id,
            &claims.role,
            &config.jwt_refresh_secret,
            config.jwt_refresh_expiry_secs,
        )?;

        Ok(TokenResponse {
            access_token,
            refresh_token,
            token_type: "Bearer".into(),
            expires_in: config.jwt_access_expiry_secs,
        })
    }

    pub async fn set_pin(
        db: &sqlx::PgPool,
        config: &AppConfig,
        user_id: Uuid,
        req: SetPinRequest,
    ) -> Result<(), AppError> {
        use crate::utils::validators::validate_pin;

        if req.pin != req.confirm_pin {
            return Err(AppError::Validation("PINs do not match".into()));
        }
        validate_pin(&req.pin)?;

        let user = UserRepository::find_by_id(db, user_id)
            .await?
            .ok_or(AppError::NotFound("User not found".into()))?;

        if !crypto::verify_password(&req.password, &user.password_hash)? {
            return Err(AppError::Unauthenticated);
        }

        let encrypted_pin = crypto::encrypt_pin(&req.pin, &config.pin_encryption_key)?;
        UserRepository::update_pin_hash(db, user_id, &encrypted_pin).await?;
        Ok(())
    }

    fn verify_totp(secret: &str, code: &str) -> Result<(), AppError> {
        use totp_rs::{Algorithm, Secret, TOTP};
        let totp = TOTP::new(
            Algorithm::SHA1,
            6,
            1,
            30,
            Secret::Encoded(secret.to_string()).to_bytes().unwrap_or_default(),
            None,
            "".to_string(),
        )
        .map_err(|e| AppError::Internal(anyhow::anyhow!("TOTP setup error: {}", e)))?;

        if !totp.check_current(code).unwrap_or(false) {
            return Err(AppError::Unauthenticated);
        }
        Ok(())
    }
}
