use axum::{extract::{State, Path, Query}, Json, response::IntoResponse};
use uuid::Uuid;

use crate::dto::transaction::*;
use crate::middleware::auth::AuthenticatedUser;
use crate::services::transaction_service::TransactionService;
use crate::repositories::transaction_repository::TransactionRepository;
use crate::startup::AppState;
use crate::utils::{pagination::PaginationParams, response};

pub async fn initiate_transfer(
    State(state): State<AppState>,
    auth: AuthenticatedUser,
    Json(req): Json<InitiateTransferRequest>,
) -> impl axum::response::IntoResponse {
    match TransactionService::initiate_nip_transfer(
        &state.db, &state.config, auth.user_id, req
    ).await {
        Ok(tx) => response::created(tx).into_response(),
        Err(e) => e.into_response(),
    }
}

pub async fn get_transaction(
    State(state): State<AppState>,
    auth: AuthenticatedUser,
    Path(id): Path<Uuid>,
) -> impl axum::response::IntoResponse {
    let tx = match TransactionRepository::find_by_id(&state.db, id).await {
        Ok(Some(t)) => t,
        Ok(None) => return crate::errors::app_error::AppError::NotFound(
            "Transaction not found".into()
        ).into_response(),
        Err(e) => return e.into_response(),
    };

    if tx.sender_id != auth.user_id && tx.receiver_id != Some(auth.user_id) {
        return crate::errors::app_error::AppError::Forbidden(
            "Access denied".into()
        ).into_response();
    }

    response::success(TransactionResponse {
        id: tx.id,
        reference: tx.reference,
        amount_kobo: tx.amount_kobo,
        currency: tx.currency,
        transaction_type: tx.transaction_type,
        status: tx.status,
        source_account_number: tx.source_account_number,
        source_bank_code: tx.source_bank_code,
        dest_account_number: tx.dest_account_number,
        dest_bank_code: tx.dest_bank_code,
        narration: tx.narration,
        created_at: tx.created_at,
        completed_at: tx.completed_at,
    }).into_response()
}

pub async fn list_transactions(
    State(state): State<AppState>,
    auth: AuthenticatedUser,
    Query(params): Query<PaginationParams>,
) -> impl axum::response::IntoResponse {
    let limit = params.sanitized_limit() as i64;
    let offset = params.offset() as i64;

    match TransactionRepository::list_for_user(&state.db, auth.user_id, limit, offset).await {
        Ok((items, total)) => {
            let responses: Vec<TransactionResponse> = items.into_iter().map(|tx| TransactionResponse {
                id: tx.id,
                reference: tx.reference,
                amount_kobo: tx.amount_kobo,
                currency: tx.currency,
                transaction_type: tx.transaction_type,
                status: tx.status,
                source_account_number: tx.source_account_number,
                source_bank_code: tx.source_bank_code,
                dest_account_number: tx.dest_account_number,
                dest_bank_code: tx.dest_bank_code,
                narration: tx.narration,
                created_at: tx.created_at,
                completed_at: tx.completed_at,
            }).collect();
            let paginated = crate::utils::pagination::PaginatedResponse::new(
                responses, params.page, params.limit, total as u64
            );
            response::paginated(paginated).into_response()
        }
        Err(e) => e.into_response(),
    }
}
