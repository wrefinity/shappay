use axum::{routing::{get, post}, Router};
use crate::handlers::transaction_handler::*;

pub fn router() -> Router<crate::startup::AppState> {
    Router::new()
        .route("/transactions", post(initiate_transfer).get(list_transactions))
        .route("/transactions/:id", get(get_transaction))
}
