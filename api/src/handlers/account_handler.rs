use axum::{extract::State, Json, response::IntoResponse};
use crate::dto::account::*;
use crate::middleware::auth::AuthenticatedUser;
use crate::services::account_service::AccountService;
use crate::startup::AppState;
use crate::utils::response;

pub async fn link_account(
    State(state): State<AppState>,
    auth: AuthenticatedUser,
    Json(req): Json<LinkAccountRequest>,
) -> impl axum::response::IntoResponse {
    match AccountService::link_account(&state.db, &state.config, auth.user_id, req).await {
        Ok(account) => response::created(account).into_response(),
        Err(e) => e.into_response(),
    }
}

pub async fn list_accounts(
    State(state): State<AppState>,
    auth: AuthenticatedUser,
) -> impl axum::response::IntoResponse {
    match AccountService::list_accounts(&state.db, auth.user_id).await {
        Ok(accounts) => response::success(accounts).into_response(),
        Err(e) => e.into_response(),
    }
}

pub async fn resolve_account_name(
    State(state): State<AppState>,
    Json(req): Json<AccountNameLookupRequest>,
) -> impl axum::response::IntoResponse {
    match AccountService::resolve_account_name(&state.config, req).await {
        Ok(result) => response::success(result).into_response(),
        Err(e) => e.into_response(),
    }
}
