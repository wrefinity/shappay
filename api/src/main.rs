use dotenvy::dotenv;
use tracing::info;

mod config;
mod dto;
mod errors;
mod handlers;
mod middleware;
mod models;
mod repositories;
mod routes;
mod services;
mod startup;
mod telemetry;
mod utils;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Load .env file (dev only, prod uses real env)
    dotenv().ok();

    // Init tracing/logging
    telemetry::tracing::init_tracing();

    // Load application config
    let config = config::app::AppConfig::from_env()?;

    info!(
        env = %config.app_env,
        port = config.app_port,
        "🚀 Shappay API starting up"
    );

    // Build and run the application
    startup::run(config).await?;

    Ok(())
}
