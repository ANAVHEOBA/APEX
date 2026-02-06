use axum::{Router, routing::get, response::IntoResponse};
use std::sync::Arc;
use crate::config::environment::Config;
use crate::config::db::Database;

pub struct AppState {
    pub config: Config,
    pub db: Database,
}

pub fn create_app(config: Config, db: Database) -> Router {
    let state = Arc::new(AppState {
        config,
        db,
    });

    // Start Scout Background Worker
    tokio::spawn(crate::services::dexscreener::start_scout_worker(state.clone()));
    
    // Start Alpha Background Worker
    tokio::spawn(crate::modules::alpha::worker::start_alpha_worker(state.clone()));

    // Start Sniper Background Worker (Only if enabled)
    tokio::spawn(crate::modules::sniper::worker::start_sniper_worker(state.clone()));

    // Start Sentinel Background Worker (Social Intelligence)
    tokio::spawn(crate::modules::sentinel::worker::start_sentinel_worker(state.clone()));

    Router::new()
        .route("/health", get(health_check))
        .nest("/auth", crate::modules::auth::routes::init())
        .nest("/scout", crate::modules::scout::routes::init())
        .nest("/auditor", crate::modules::auditor::routes::init())
        .nest("/ghost", crate::modules::ghost::routes::init())
        .with_state(state)
}

async fn health_check() -> impl IntoResponse {
    "OK"
}
