use axum::{routing::{get, post}, Router};
use crate::handlers::kyc_handler::*;

pub fn router() -> Router<crate::startup::AppState> {
    Router::new()
        .route("/kyc", get(get_kyc_status))
        .route("/kyc/bvn", post(submit_bvn))
}
