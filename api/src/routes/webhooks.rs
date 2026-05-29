use axum::{routing::post, Router};
use crate::handlers::webhook_handler::*;

pub fn router() -> Router<crate::startup::AppState> {
    Router::new()
        .route("/webhooks/nip", post(nip_callback))
}
