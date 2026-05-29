use axum::{extract::State, Json, response::IntoResponse};
use crate::dto::transaction::NipWebhookPayload;
use crate::services::transaction_service::TransactionService;
use crate::startup::AppState;
use crate::utils::response;

/// NIBSS NIP webhook — called by the bank/NIBSS when a transaction settles.
/// In production, validate the webhook signature (HMAC or mTLS).
pub async fn nip_callback(
    State(state): State<AppState>,
    Json(payload): Json<NipWebhookPayload>,
) -> impl axum::response::IntoResponse {
    match TransactionService::handle_webhook(&state.db, payload).await {
        Ok(_) => response::message("Webhook processed").into_response(),
        Err(e) => e.into_response(),
    }
}
