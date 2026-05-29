use std::sync::Arc;

use axum::Router;
use sqlx::postgres::PgPoolOptions;
use tokio::net::TcpListener;
use tracing::info;

use crate::config::app::AppConfig;
use crate::config::redis::RedisPool;
use crate::routes;

/// Shared application state injected into every handler via Axum's State extractor.
#[derive(Clone)]
pub struct AppState {
    pub config: Arc<AppConfig>,
    pub db: sqlx::PgPool,
    pub redis: RedisPool,
}

pub async fn run(config: AppConfig) -> anyhow::Result<()> {
    // ── Database pool ──────────────────────────────────────────────────────
    let db = PgPoolOptions::new()
        .max_connections(config.database_max_connections)
        .min_connections(config.database_min_connections)
        .connect(&config.database_url)
        .await?;

    // Run pending migrations automatically on startup
    sqlx::migrate!("./migrations").run(&db).await?;
    info!("✅ Database migrations applied");

    // ── Redis pool ─────────────────────────────────────────────────────────
    let redis = crate::config::redis::create_pool(&config.redis_url).await?;
    info!("✅ Redis connected");

    // ── App state ──────────────────────────────────────────────────────────
    let state = AppState {
        config: Arc::new(config.clone()),
        db,
        redis,
    };

    // ── Router ─────────────────────────────────────────────────────────────
    let app = build_router(state);

    // ── Listen ─────────────────────────────────────────────────────────────
    let addr = format!("0.0.0.0:{}", config.app_port);
    let listener = TcpListener::bind(&addr).await?;
    info!("🌍 Listening on http://{}", addr);

    axum::serve(listener, app).await?;
    Ok(())
}

fn build_router(state: AppState) -> Router {
    use crate::middleware::request_id::RequestIdLayer;
    use tower_http::{
        compression::CompressionLayer,
        cors::{Any, CorsLayer},
        limit::RequestBodyLimitLayer,
        trace::TraceLayer,
    };

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    Router::new()
        .merge(routes::health::router())
        .nest("/api/v1", routes::v1_router(state.clone()))
        .layer(RequestBodyLimitLayer::new(5 * 1024 * 1024)) // 5 MB max body
        .layer(CompressionLayer::new())
        .layer(TraceLayer::new_for_http())
        .layer(RequestIdLayer)
        .layer(cors)
        .with_state(state)
}
