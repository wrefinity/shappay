// Re-export commonly used types across modules
pub use errors::app_error::AppError;
pub type AppResult<T> = Result<T, AppError>;

pub mod config;
pub mod dto;
pub mod errors;
pub mod handlers;
pub mod middleware;
pub mod models;
pub mod repositories;
pub mod routes;
pub mod services;
pub mod startup;
pub mod telemetry;
pub mod utils;
