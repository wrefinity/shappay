use axum::{extract::State, Json, response::IntoResponse};
use crate::dto::kyc::*;
use crate::middleware::auth::AuthenticatedUser;
use crate::services::kyc_service::KycService;
use crate::startup::AppState;
use crate::utils::response;

pub async fn submit_bvn(
    State(state): State<AppState>,
    auth: AuthenticatedUser,
    Json(req): Json<SubmitBvnRequest>,
) -> impl axum::response::IntoResponse {
    match KycService::submit_bvn(&state.db, auth.user_id, req).await {
        Ok(_) => response::message("BVN submitted and verified").into_response(),
        Err(e) => e.into_response(),
    }
}

pub async fn get_kyc_status(
    State(state): State<AppState>,
    auth: AuthenticatedUser,
) -> impl axum::response::IntoResponse {
    match KycService::get_status(&state.db, &state.config, auth.user_id).await {
        Ok(status) => response::success(status).into_response(),
        Err(e) => e.into_response(),
    }
}
