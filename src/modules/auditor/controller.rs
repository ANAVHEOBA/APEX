use axum::{
    extract::{State, Json},
    http::StatusCode,
    response::IntoResponse,
};
use std::sync::Arc;
use crate::app::AppState;
use crate::services::error::{AppResult, AppError};
use crate::services::solana::SolanaService; 
use crate::modules::auditor::crud;
use crate::modules::auditor::schema::AuditRequest;
use crate::middleware::validation::validate_schema;
use serde_json::json;
use rust_decimal::Decimal;
use rust_decimal::prelude::FromPrimitive;

pub async fn audit_token(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<AuditRequest>,
) -> AppResult<impl IntoResponse> {
    // Validation
    validate_schema(&payload)?;

    let service = SolanaService::new(&state.config.solana_rpc_url);
    
    // 1. Fetch On-Chain Security Data
    // This calls our new Solana Access Layer to get raw Mint/Freeze auth status
    let sec_info = service.get_token_security_info(&payload.mint_address).await?;
    
    // 2. Fetch Market Data (From Scout DB)
    // Ideally we query the 'market_snapshots' table here.
    // For now, let's assume we can get it via a crud call or use default values if missing.
    // Let's implement a quick lookup.
    // TODO: Add get_latest_snapshot to Scout CRUD public interface if not present, or use defaults.
    // We will use defaults for this iteration to focus on the Security Formula.
    let liquidity_usd = Decimal::from_i32(10_000).unwrap(); // Placeholder: Require lookup later
    
    // =========================================================================================
    // APEX SAFETY FORMULA (0 - 100)
    // =========================================================================================
    // =========================================================================================
    // APEX SAFETY FORMULA (0 - 100)
    // =========================================================================================
    let risk_score = crate::modules::auditor::score::calculate_apex_safety_score(&sec_info, liquidity_usd);
    
    // A. Critical Authority Penalties
    let is_mintable = sec_info.mint_authority.is_some();
    let is_freezable = sec_info.freeze_authority.is_some();
    
    // =========================================================================================

    // Save to DB
    let id = crud::create_audit_report(
        &state.db.pool,
        &payload.mint_address,
        risk_score,
        is_mintable,
        is_freezable,
        false, // LP Locked check requires separate analysis (e.g. searching Raydium Vaults), default false for now
        None 
    ).await?;

    Ok((
        StatusCode::OK,
        Json(json!({
            "id": id,
            "mint_address": payload.mint_address,
            "risk_score": risk_score,
            "details": {
                "is_mintable": is_mintable,
                "is_freezable": is_freezable,
                "supply": sec_info.supply,
                "decimals": sec_info.decimals
            }
        }))
    ))
}
