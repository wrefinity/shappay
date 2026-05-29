use axum::{extract::{State, Path, Query}, Json, response::IntoResponse};

use crate::dto::auth::*;
use crate::middleware::auth::AuthenticatedUser;
use crate::services::auth_service::AuthService;
use crate::startup::AppState;
use crate::utils::response;

pub async fn send_verification(
    State(state): State<AppState>,
    Json(req): Json<crate::dto::verification::SendVerificationEmailRequest>,
) -> impl axum::response::IntoResponse {
    match AuthService::send_verification_email(&state.db, req).await {
        Ok(_) => response::message("Verification code sent").into_response(),
        Err(e) => e.into_response(),
    }
}

pub async fn verify_and_register(
    State(state): State<AppState>,
    Json(req): Json<crate::dto::verification::RegisterWithTokenRequest>,
) -> impl axum::response::IntoResponse {
    match AuthService::register_with_token(&state.db, &state.config, req).await {
        Ok(user) => response::created(user).into_response(),
        Err(e) => e.into_response(),
    }
}

pub async fn login(
    State(state): State<AppState>,
    Json(req): Json<LoginRequest>,
) -> impl axum::response::IntoResponse {
    let mut redis = state.redis.clone();
    match AuthService::login(&state.db, &mut redis, &state.config, req).await {
        Ok(tokens) => response::success(tokens).into_response(),
        Err(e) => e.into_response(),
    }
}

pub async fn refresh(
    State(state): State<AppState>,
    Json(req): Json<RefreshRequest>,
) -> impl axum::response::IntoResponse {
    match AuthService::refresh(&state.db, &state.config, req).await {
        Ok(tokens) => response::success(tokens).into_response(),
        Err(e) => e.into_response(),
    }
}

pub async fn set_pin(
    State(state): State<AppState>,
    auth: AuthenticatedUser,
    Json(req): Json<SetPinRequest>,
) -> impl axum::response::IntoResponse {
    match AuthService::set_pin(&state.db, &state.config, auth.user_id, req).await {
        Ok(_) => response::message("PIN set successfully").into_response(),
        Err(e) => e.into_response(),
    }
}
