use axum::{
    extract::{State, Query, Path},
    Json,
    http::StatusCode,
    response::IntoResponse,
};
use std::sync::Arc;
use crate::app::AppState;
use crate::services::error::{AppResult, AppError};
use crate::modules::scout::schema::{CreateTokenRequest, CreateSnapshotRequest, TokenFilterParams, TokenListResponse, PaginationMeta};
use crate::modules::scout::crud;
use serde_json::json;
use rust_decimal::prelude::ToPrimitive;

use crate::middleware::auth::Claims;
use crate::middleware::validation::{validate_scout_token_request, validate_scout_snapshot};

pub async fn discover_token(
    State(state): State<Arc<AppState>>,
    _claims: Claims,
    Json(payload): Json<CreateTokenRequest>,
) -> AppResult<impl IntoResponse> {
    // Validation
    validate_scout_token_request(&payload)?;
    
    // Check if token already exists to return 409 Conflict instead of generic DB error if possible
    // actually crud handles it and returns AppError::Conflict

    let id = crud::create_token_candidate(
        &state.db.pool,
        &payload.mint_address,
        &payload.symbol,
        &payload.name,
        payload.decimals,
        payload.supply,
        payload.verified.unwrap_or(false),
    ).await?;

    Ok((
        StatusCode::CREATED,
        Json(json!({ 
            "id": id,
            "mint_address": payload.mint_address,
            "symbol": payload.symbol
        }))
    ))
}

pub async fn create_snapshot(
    State(state): State<Arc<AppState>>,
    _claims: Claims,
    Json(payload): Json<CreateSnapshotRequest>,
) -> AppResult<impl IntoResponse> {
    // Validation
    validate_scout_snapshot(&payload)?;

    // Verify token exists first
    if crud::get_token_by_mint(&state.db.pool, &payload.mint_address).await?.is_none() {
        return Err(AppError::NotFound(format!("Token {} not found", payload.mint_address)));
    }
    
    let id = crud::create_market_snapshot(
        &state.db.pool,
        &payload.mint_address,
        payload.price_usd,
        payload.volume_24h,
        payload.liquidity,
        payload.price_change_24h,
        payload.market_cap,
        payload.holder_count,
    ).await?;

    Ok((
        StatusCode::CREATED,
        Json(json!({
            "id": id,
            "mint_address": payload.mint_address,
            "volume_24h": payload.volume_24h.to_f64().unwrap_or(0.0),
            "liquidity": payload.liquidity.to_f64().unwrap_or(0.0)
        }))
    ))
}

pub async fn get_tokens(
    State(state): State<Arc<AppState>>,
    Query(params): Query<TokenFilterParams>,
) -> AppResult<impl IntoResponse> {
    let page = params.page.unwrap_or(1);
    let limit = params.limit.unwrap_or(50);
    
    // Validate limits
    if limit > 100 {
        return Err(AppError::BadRequest("limit cannot exceed 100".to_string()));
    }
    if page == 0 {
        return Err(AppError::BadRequest("Page must be greater than 0".to_string()));
    }
    
    let offset = (page - 1) * limit;

    let (tokens, total) = crud::get_filtered_tokens(
        &state.db.pool,
        params.min_volume,
        params.min_liquidity,
        params.verified,
        params.sort_by,
        params.order,
        limit,
        offset,
    ).await?;

    let total_pages = (total as f64 / limit as f64).ceil() as u64;

    Ok(Json(TokenListResponse {
        data: tokens,
        pagination: PaginationMeta {
            page,
            limit,
            total,
            total_pages,
        }
    }))
}

pub async fn get_token_snapshot(
    State(state): State<Arc<AppState>>,
    Path(mint_address): Path<String>,
) -> AppResult<impl IntoResponse> {
    match crud::get_latest_snapshot(&state.db.pool, &mint_address).await? {
        Some(snapshot) => Ok(Json(snapshot)),
        None => Err(AppError::NotFound("Snapshot not found".to_string())),
    }
}

pub async fn get_snapshot_history(
    State(state): State<Arc<AppState>>,
    Path(mint_address): Path<String>,
    Query(params): Query<TokenFilterParams>,
) -> AppResult<impl IntoResponse> {
    let limit = params.limit.unwrap_or(10);
    let snapshots = crud::get_snapshot_history(&state.db.pool, &mint_address, limit).await?;
    Ok(Json(snapshots))
}

pub async fn delete_token(
    State(state): State<Arc<AppState>>,
    _claims: Claims,
    Path(mint_address): Path<String>,
) -> AppResult<impl IntoResponse> {
    crud::delete_token(&state.db.pool, &mint_address).await?;
    Ok(StatusCode::NO_CONTENT)
}
