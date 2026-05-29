use axum::{routing::post, Router};
use crate::handlers::qr_handler::*;

pub fn router() -> Router<crate::startup::AppState> {
    Router::new()
        .route("/qr/static", post(generate_static_qr))
        .route("/qr/dynamic", post(generate_dynamic_qr))
        .route("/qr/scan", post(scan_qr))
}
