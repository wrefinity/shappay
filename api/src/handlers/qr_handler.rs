use axum::{extract::State, Json, response::IntoResponse};
use crate::dto::qr::*;
use crate::middleware::auth::AuthenticatedUser;
use crate::services::qr_service::QrService;
use crate::startup::AppState;
use crate::utils::response;

pub async fn generate_static_qr(
    State(state): State<AppState>,
    auth: AuthenticatedUser,
    Json(req): Json<GenerateStaticQrRequest>,
) -> impl axum::response::IntoResponse {
    match QrService::generate_static(&state.db, &state.config, auth.user_id, req).await {
        Ok(qr) => response::created(qr).into_response(),
        Err(e) => e.into_response(),
    }
}

pub async fn generate_dynamic_qr(
    State(state): State<AppState>,
    auth: AuthenticatedUser,
    Json(req): Json<GenerateDynamicQrRequest>,
) -> impl axum::response::IntoResponse {
    match QrService::generate_dynamic(&state.db, &state.config, auth.user_id, req).await {
        Ok(qr) => response::created(qr).into_response(),
        Err(e) => e.into_response(),
    }
}

pub async fn scan_qr(
    State(state): State<AppState>,
    _auth: AuthenticatedUser,
    Json(req): Json<ScanQrRequest>,
) -> impl axum::response::IntoResponse {
    match QrService::scan(&state.config, req).await {
        Ok(result) => response::success(result).into_response(),
        Err(e) => e.into_response(),
    }
}
