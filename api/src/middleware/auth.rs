use axum::{
    async_trait,
    extract::FromRequestParts,
    http::{request::Parts, StatusCode},
    RequestPartsExt,
};
use axum_extra::{
    headers::{authorization::Bearer, Authorization},
    TypedHeader,
};
use uuid::Uuid;

use crate::errors::app_error::AppError;
use crate::startup::AppState;
use crate::utils::jwt;

/// Extractor that validates the Bearer JWT and injects user context.
#[derive(Debug, Clone)]
pub struct AuthenticatedUser {
    pub user_id: Uuid,
    pub role: String,
    pub jti: String,
}

#[async_trait]
impl FromRequestParts<AppState> for AuthenticatedUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        // Extract Bearer token from Authorization header
        let TypedHeader(Authorization(bearer)) = parts
            .extract::<TypedHeader<Authorization<Bearer>>>()
            .await
            .map_err(|_| AppError::Unauthenticated)?;

        // Verify JWT
        let claims = jwt::verify_token(bearer.token(), &state.config.jwt_access_secret)?;

        // Ensure it's an access token (not a refresh token)
        if claims.token_type != jwt::TokenType::Access {
            return Err(AppError::Unauthenticated);
        }

        // TODO: Check Redis blocklist for revoked JTIs
        // let key = format!("blocklist:{}", claims.jti);
        // if redis.exists(key).await? { return Err(AppError::Unauthenticated); }

        let user_id = Uuid::parse_str(&claims.sub)
            .map_err(|_| AppError::Unauthenticated)?;

        Ok(AuthenticatedUser {
            user_id,
            role: claims.role,
            jti: claims.jti,
        })
    }
}

/// Admin-only guard — use in admin routes.
pub struct AdminUser(pub AuthenticatedUser);

#[async_trait]
impl FromRequestParts<AppState> for AdminUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let user = AuthenticatedUser::from_request_parts(parts, state).await?;
        if user.role != "admin" && user.role != "superadmin" {
            return Err(AppError::Forbidden("Admin access required".into()));
        }
        Ok(AdminUser(user))
    }
}
