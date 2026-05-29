use axum::{routing::post, Router};
use crate::handlers::auth_handler::*;

pub fn router() -> Router<crate::startup::AppState> {
    Router::new()
        .route("/auth/send-verification", post(send_verification))
        .route("/auth/verify-register", post(verify_and_register))
        .route("/auth/login", post(login))
        .route("/auth/refresh", post(refresh))
        .route("/auth/pin", post(set_pin))
}
