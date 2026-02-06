use axum::routing::{get, post};
use axum::Router;
use std::sync::Arc;
use crate::app::AppState;
use crate::modules::auth::controller;

pub fn init() -> Router<Arc<AppState>> {
    Router::new()
        .route("/challenge", post(controller::get_challenge))
        .route("/login", post(controller::login))
        .route("/me", get(controller::get_me))
}
