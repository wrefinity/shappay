use axum::{extract::State, Json, response::IntoResponse};
use crate::middleware::auth::AuthenticatedUser;
use crate::services::wallet_service::WalletService;
use crate::startup::AppState;
use crate::utils::response;

pub async fn get_balance(
    State(state): State<AppState>,
    auth: AuthenticatedUser,
) -> impl axum::response::IntoResponse {
    match WalletService::get_balance(&state.db, auth.user_id).await {
        Ok(wallet) => response::success(wallet).into_response(),
        Err(e) => e.into_response(),
    }
}
