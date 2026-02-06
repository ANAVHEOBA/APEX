use axum::{
    routing::get,
    extract::{Path, State},
    Json, Router,
};
use std::sync::Arc;
use crate::app::AppState;
use crate::services::error::AppResult;
use super::service::GhostService;
use super::service::ProofOfThought;

pub fn init() -> Router<Arc<AppState>> {
    Router::new()
        .route("/proofs/{mint_address}", get(get_proof))
}

async fn get_proof(
    State(state): State<Arc<AppState>>,
    Path(mint_address): Path<String>,
) -> AppResult<Json<ProofOfThought>> {
    let proof = GhostService::get_proof(&state.db.pool, &mint_address).await?;
    Ok(Json(proof))
}
