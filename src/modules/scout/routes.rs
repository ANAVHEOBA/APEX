use axum::{
    routing::{get, post, delete},
    Router,
};
use crate::app::AppState;
use std::sync::Arc;
use crate::modules::scout::controller;

pub fn init() -> Router<Arc<AppState>> {
    Router::new()
        .route("/discover", post(controller::discover_token))
        .route("/tokens", get(controller::get_tokens))
        .route("/tokens/{mint_address}", delete(controller::delete_token))
        .route("/snapshot", post(controller::create_snapshot))
        .route("/snapshot/{mint_address}", get(controller::get_token_snapshot))
        .route("/snapshot/{mint_address}/history", get(controller::get_snapshot_history))
}
