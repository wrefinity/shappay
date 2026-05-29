pub mod health;
mod auth;
mod accounts;
mod qr;
mod transactions;
mod wallets;
mod kyc;
mod webhooks;

use axum::Router;
use crate::startup::AppState;

pub fn v1_router(state: AppState) -> Router<AppState> {
    Router::new()
        .merge(auth::router())
        .merge(accounts::router())
        .merge(qr::router())
        .merge(transactions::router())
        .merge(wallets::router())
        .merge(kyc::router())
        .merge(webhooks::router())
}
