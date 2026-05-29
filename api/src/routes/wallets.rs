use axum::{routing::get, Router};
use crate::handlers::wallet_handler::*;

pub fn router() -> Router<crate::startup::AppState> {
    Router::new()
        .route("/wallet", get(get_balance))
}
