use axum::routing::post;
use axum::Router;
use std::sync::Arc;
use crate::app::AppState;
use crate::modules::auditor::controller;

pub fn init() -> Router<Arc<AppState>> {
    Router::new()
        .route("/audit", post(controller::audit_token))
}
