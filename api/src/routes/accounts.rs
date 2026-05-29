use axum::{routing::{get, post}, Router};
use crate::handlers::account_handler::*;

pub fn router() -> Router<crate::startup::AppState> {
    Router::new()
        .route("/accounts", post(link_account).get(list_accounts))
        .route("/accounts/resolve", post(resolve_account_name))
}
