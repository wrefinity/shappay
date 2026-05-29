use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::app_error::AppError;
use crate::models::user::{KycLevel, User, UserRole, UserStatus};

pub struct UserRepository;

impl UserRepository {
    pub async fn create(
        db: &PgPool,
        email: &str,
        phone: &str,
        first_name: &str,
        last_name: &str,
        password_hash: &str,
    ) -> Result<User, AppError> {
        let user = sqlx::query_as!(
            User,
            r#"
            INSERT INTO users (id, email, phone, first_name, last_name, password_hash,
                               role, status, totp_enabled, kyc_level, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6,
                    'customer'::user_role, 'pending_verification'::user_status,
                    false, 'tier1'::kyc_level, NOW(), NOW())
            RETURNING
                id, email, phone, first_name, last_name, password_hash, pin_hash,
                role AS "role: UserRole",
                status AS "status: UserStatus",
                totp_secret, totp_enabled,
                kyc_level AS "kyc_level: KycLevel",
                created_at, updated_at
            "#,
            Uuid::new_v4(),
            email,
            phone,
            first_name,
            last_name,
            password_hash,
        )
        .fetch_one(db)
        .await?;
        Ok(user)
    }

    pub async fn find_by_id(db: &PgPool, id: Uuid) -> Result<Option<User>, AppError> {
        let user = sqlx::query_as!(
            User,
            r#"
            SELECT id, email, phone, first_name, last_name, password_hash, pin_hash,
                   role AS "role: UserRole",
                   status AS "status: UserStatus",
                   totp_secret, totp_enabled,
                   kyc_level AS "kyc_level: KycLevel",
                   created_at, updated_at
            FROM users WHERE id = $1
            "#,
            id
        )
        .fetch_optional(db)
        .await?;
        Ok(user)
    }

    pub async fn find_by_email(db: &PgPool, email: &str) -> Result<Option<User>, AppError> {
        let user = sqlx::query_as!(
            User,
            r#"
            SELECT id, email, phone, first_name, last_name, password_hash, pin_hash,
                   role AS "role: UserRole",
                   status AS "status: UserStatus",
                   totp_secret, totp_enabled,
                   kyc_level AS "kyc_level: KycLevel",
                   created_at, updated_at
            FROM users WHERE email = $1
            "#,
            email
        )
        .fetch_optional(db)
        .await?;
        Ok(user)
    }

    pub async fn find_by_phone(db: &PgPool, phone: &str) -> Result<Option<User>, AppError> {
        let user = sqlx::query_as!(
            User,
            r#"
            SELECT id, email, phone, first_name, last_name, password_hash, pin_hash,
                   role AS "role: UserRole",
                   status AS "status: UserStatus",
                   totp_secret, totp_enabled,
                   kyc_level AS "kyc_level: KycLevel",
                   created_at, updated_at
            FROM users WHERE phone = $1
            "#,
            phone
        )
        .fetch_optional(db)
        .await?;
        Ok(user)
    }

    pub async fn update_pin_hash(
        db: &PgPool,
        user_id: Uuid,
        pin_hash: &str,
    ) -> Result<(), AppError> {
        sqlx::query!(
            "UPDATE users SET pin_hash = $1, updated_at = NOW() WHERE id = $2",
            pin_hash,
            user_id
        )
        .execute(db)
        .await?;
        Ok(())
    }

    pub async fn update_totp_secret(
        db: &PgPool,
        user_id: Uuid,
        secret: &str,
        enabled: bool,
    ) -> Result<(), AppError> {
        sqlx::query!(
            "UPDATE users SET totp_secret = $1, totp_enabled = $2, updated_at = NOW() WHERE id = $3",
            secret,
            enabled,
            user_id
        )
        .execute(db)
        .await?;
        Ok(())
    }

    pub async fn update_kyc_level(
        db: &PgPool,
        user_id: Uuid,
        level: &str,
    ) -> Result<(), AppError> {
        sqlx::query!(
            "UPDATE users SET kyc_level = $1::kyc_level, updated_at = NOW() WHERE id = $2",
            level,
            user_id
        )
        .execute(db)
        .await?;
        Ok(())
    }

    pub async fn update_status(
        db: &PgPool,
        user_id: Uuid,
        status: &str,
    ) -> Result<(), AppError> {
        sqlx::query!(
            "UPDATE users SET status = $1::user_status, updated_at = NOW() WHERE id = $2",
            status,
            user_id
        )
        .execute(db)
        .await?;
        Ok(())
    }

    pub async fn email_exists(db: &PgPool, email: &str) -> Result<bool, AppError> {
        let row = sqlx::query!("SELECT id FROM users WHERE email = $1", email)
            .fetch_optional(db)
            .await?;
        Ok(row.is_some())
    }

    pub async fn phone_exists(db: &PgPool, phone: &str) -> Result<bool, AppError> {
        let row = sqlx::query!("SELECT id FROM users WHERE phone = $1", phone)
            .fetch_optional(db)
            .await?;
        Ok(row.is_some())
    }
}
