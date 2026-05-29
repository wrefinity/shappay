use axum::{http::StatusCode, response::IntoResponse, Json};
use serde::Serialize;
use serde_json::{json, Value};

use crate::utils::pagination::PaginatedResponse;

pub fn success<T: Serialize>(data: T) -> impl IntoResponse {
    (
        StatusCode::OK,
        Json(json!({ "success": true, "data": data })),
    )
}

pub fn created<T: Serialize>(data: T) -> impl IntoResponse {
    (
        StatusCode::CREATED,
        Json(json!({ "success": true, "data": data })),
    )
}

pub fn paginated<T: Serialize>(response: PaginatedResponse<T>) -> impl IntoResponse {
    (
        StatusCode::OK,
        Json(json!({
            "success": true,
            "data": response.data,
            "meta": response.meta,
        })),
    )
}

pub fn no_content() -> impl IntoResponse {
    StatusCode::NO_CONTENT
}

pub fn message(msg: &str) -> impl IntoResponse {
    (
        StatusCode::OK,
        Json(json!({ "success": true, "message": msg })),
    )
}
