mod auth;
mod config;
mod error;
mod middleware;
mod routes;
mod scheduler;
mod state;
mod telegram;
mod ws;

use axum::{
    middleware::from_fn_with_state,
    routing::{get, post},
    Router,
};
use config::AppConfig;
use state::AppState;
use std::{collections::HashMap, net::SocketAddr, sync::Arc};
use tokio::net::TcpListener;
use tokio::sync::Mutex;
use sqlx::PgConnection;
use sqlx::Connection;
use tower_http::{
    cors::{Any, CorsLayer},
    trace::TraceLayer,
};
use tracing::info;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();
    let config = AppConfig::from_env();
    // Ensure the target database exists. Connect to the default `postgres` database
    // using the same connection info (replace the path) and create the database if missing.
    if let Some((base, db_name)) = config.database_url.rsplit_once('/') {
        let admin_url = format!("{}/postgres", base);
        let mut admin_conn = PgConnection::connect(&admin_url).await?;
        let exists: Option<i32> = sqlx::query_scalar("SELECT 1 FROM pg_database WHERE datname = $1")
            .bind(db_name)
            .fetch_optional(&mut admin_conn)
            .await?;
        if exists.is_none() {
            sqlx::query(&format!("CREATE DATABASE \"{}\"", db_name))
                .execute(&mut admin_conn)
                .await?;
            tracing::info!(db = %db_name, "Created database");
        } else {
            tracing::info!(db = %db_name, "Database exists");
        }
        // Ensure a `screener` role exists with the default password used by the
        // project's default config. If it doesn't exist, create it.
        let role_name = "screener";
        let role_exists: Option<i32> = sqlx::query_scalar("SELECT 1 FROM pg_roles WHERE rolname = $1")
            .bind(role_name)
            .fetch_optional(&mut admin_conn)
            .await?;
        if role_exists.is_none() {
            // Default password expected by config.rs
            let role_password = "screener123";
            sqlx::query(&format!("CREATE ROLE \"{}\" WITH LOGIN PASSWORD '{}'", role_name, role_password))
                .execute(&mut admin_conn)
                .await?;
            tracing::info!(role = %role_name, "Created role");
        } else {
            tracing::info!(role = %role_name, "Role exists");
        }
    }
    let pool = db::create_pool(&config.database_url).await?;
    sqlx::migrate!("../../migrations").run(&pool).await?;
    scheduler::start_scheduler(pool.clone(), config.clone()).await?;
    let state = AppState {
        pool,
        config: config.clone(),
        rate_limiter: Arc::new(Mutex::new(HashMap::new())),
    };
    let app_state = state.clone();
    let app = Router::new()
        .route("/api/auth/register", post(auth::register))
        .route("/api/auth/login", post(auth::login))
        .route("/api/auth/logout", post(auth::logout))
        .route("/api/screener", get(routes::screener))
        .route("/api/screener/signals", get(routes::signals))
        .route("/api/stocks", get(routes::stocks_all))
        .route("/api/stocks/:ticker", get(routes::stock_detail))
        .route("/api/stocks/:ticker/ohlcv", get(routes::stock_ohlcv))
        .route(
            "/api/stocks/:ticker/indicators",
            get(routes::stock_indicators),
        )
        .route("/api/stocks/:ticker/analysis", get(routes::stock_analysis))
        .route("/api/stocks/:ticker/news", get(routes::stock_news))
        .route(
            "/api/stocks/:ticker/fundamental",
            get(routes::stock_fundamental),
        )
        .route(
            "/api/stocks/:ticker/analyze",
            post(routes::trigger_analysis),
        )
        .route("/api/watchlist", get(routes::watchlist_get))
        .route(
            "/api/watchlist/:ticker",
            post(routes::watchlist_add).delete(routes::watchlist_remove),
        )
        .route("/api/admin/scrape/ohlcv", post(routes::admin_scrape_ohlcv))
        .route("/api/admin/scrape/news", post(routes::admin_scrape_news))
        .route("/api/admin/queue", get(routes::admin_queue))
        .route("/api/telegram/webhook", post(routes::telegram_webhook))
        .route("/api/ws", get(ws::ws_handler))
        .with_state(state)
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(Any)
                .allow_headers(Any),
        )
        .layer(from_fn_with_state(app_state, middleware::rate_limit))
        .layer(TraceLayer::new_for_http());
    let addr = SocketAddr::from(([0, 0, 0, 0], config.api_port));
    let listener = TcpListener::bind(addr).await?;
    info!("API listening on {}", addr);
    axum::serve(listener, app).await?;
    Ok(())
}
