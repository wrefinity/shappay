use axum::{routing::get, Router};
use serde_json::json;

pub fn router() -> Router<crate::startup::AppState> {
    Router::new().route("/health", get(health_check))
}

async fn health_check() -> axum::Json<serde_json::Value> {
    axum::Json(json!({
        "status": "ok",
        "service": "shappay-api",
        "version": env!("CARGO_PKG_VERSION"),
    }))
}
