use crate::services::error::{AppResult, AppError};
use crate::modules::scout::crud;
use crate::app::AppState;
use serde::Deserialize;
use rust_decimal::Decimal;
use std::sync::Arc;
use tokio::time::{sleep, Duration};
use reqwest::Client;
use std::str::FromStr;
use rust_decimal::prelude::FromPrimitive;

use crate::services::solana::SolanaService;
use crate::modules::auditor::{crud as auditor_crud, score};

#[derive(Debug, Deserialize)]
struct DexScreenerResponse {
    pairs: Option<Vec<DexPair>>,
}

#[derive(Debug, Deserialize)]
pub struct DexPair {
    #[serde(rename = "chainId")]
    pub chain_id: String,
    #[serde(rename = "dexId")]
    pub dex_id: String,
    #[serde(rename = "pairAddress")]
    pub pair_address: String,
    #[serde(rename = "baseToken")]
    pub base_token: DexToken,
    #[serde(rename = "quoteToken")]
    pub quote_token: DexToken,
    #[serde(rename = "priceUsd")]
    pub price_usd: Option<String>,
    pub volume: Option<DexVolume>,
    pub liquidity: Option<DexLiquidity>,
    #[serde(rename = "priceChange")]
    pub price_change: Option<DexPriceChange>,
    pub fdv: Option<f64>,
    #[serde(rename = "pairCreatedAt")]
    pub pair_created_at: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct DexToken {
    pub address: String,
    pub name: String,
    pub symbol: String,
}

#[derive(Debug, Deserialize)]
pub struct DexVolume {
    pub h24: Option<f64>,
}

#[derive(Debug, Deserialize)]
pub struct DexLiquidity {
    pub usd: Option<f64>,
}

#[derive(Debug, Deserialize)]
pub struct DexPriceChange {
    pub h24: Option<f64>,
}

pub struct DexScreenerService {
    client: Client,
    base_url: String,
}

impl DexScreenerService {
    pub fn new(base_url: String) -> Self {
        Self {
            client: Client::new(),
            base_url,
        }
    }

    pub async fn fetch_latest_pairs(&self) -> AppResult<Vec<DexPair>> {
        let url = format!("{}/search?q=solana", self.base_url); 
        
        let response = self.client.get(&url)
            .send()
            .await
            .map_err(|e| AppError::Internal(anyhow::anyhow!("Reqwest error: {}", e)))?;

        if !response.status().is_success() {
             return Err(AppError::Internal(anyhow::anyhow!("DexScreener API error: {}", response.status())));
        }

        let data: DexScreenerResponse = response.json().await
            .map_err(|e| AppError::Internal(anyhow::anyhow!("JSON parse error: {}", e)))?;

        Ok(data.pairs.unwrap_or_default())
    }
}

pub async fn start_scout_worker(state: Arc<AppState>) {
    tracing::info!("Starting Scout Background Worker...");
    let service = DexScreenerService::new(state.config.dexscreener_api_url.clone());
    let solana_service = SolanaService::new(&state.config.solana_rpc_url);

    loop {
        tracing::info!("Scout Worker: Fetching new tokens...");
        
        match service.fetch_latest_pairs().await {
            Ok(pairs) => {
                let mut new_count = 0;
                let pair_count = pairs.len();
                for pair in pairs {
                    if pair.chain_id != "solana" { continue; }
                    
                    // Create Token Candidate
                    let result = crud::create_token_candidate(
                        &state.db.pool,
                        &pair.base_token.address,
                        &pair.base_token.symbol,
                        &pair.base_token.name,
                        9, 
                        None,
                        false 
                    ).await;

                    match result {
                        Ok(_) => {
                            new_count += 1;
                            
                            // AUTO-AUDIT:
                            match solana_service.get_token_security_info(&pair.base_token.address).await {
                                Ok(sec_info) => {
                                    let liq = pair.liquidity.as_ref().and_then(|l| l.usd).map(|v| Decimal::from_f64_retain(v).unwrap_or(Decimal::ZERO)).unwrap_or(Decimal::ZERO);
                                    
                                    let score = score::calculate_apex_safety_score(&sec_info, liq);
                                    
                                    let _ = auditor_crud::create_audit_report(
                                        &state.db.pool,
                                        &pair.base_token.address,
                                        score,
                                        sec_info.mint_authority.is_some(),
                                        sec_info.freeze_authority.is_some(),
                                        false, 
                                        None
                                    ).await;
                                    
                                    tracing::info!("Auto-Audited {}: Score {}", pair.base_token.symbol, score);
                                },
                                Err(e) => {
                                    tracing::error!("Failed to auto-audit {}: {}", pair.base_token.symbol, e);
                                }
                            }
                        },
                        Err(AppError::Conflict(_)) => {
                            // Token exists, proceed
                        },
                        Err(e) => {
                            tracing::error!("Failed to save token {}: {}", pair.base_token.symbol, e);
                            continue;
                        }
                    }

                    // Save Snapshot
                    let price = pair.price_usd.and_then(|p| Decimal::from_str_exact(&p).ok()).unwrap_or(Decimal::ZERO);
                    let vol = pair.volume.as_ref().and_then(|v| v.h24).map(|v| Decimal::from_f64_retain(v).unwrap_or(Decimal::ZERO)).unwrap_or(Decimal::ZERO);
                    let liq = pair.liquidity.as_ref().and_then(|l| l.usd).map(|v| Decimal::from_f64_retain(v).unwrap_or(Decimal::ZERO)).unwrap_or(Decimal::ZERO);
                    let change = pair.price_change.as_ref().and_then(|c| c.h24).map(|v| Decimal::from_f64_retain(v).unwrap_or(Decimal::ZERO));
                    let mcap = pair.fdv.map(|v| Decimal::from_f64_retain(v).unwrap_or(Decimal::ZERO));

                    let _ = crud::create_market_snapshot(
                        &state.db.pool,
                        &pair.base_token.address,
                        price,
                        vol,
                        liq,
                        change,
                        mcap,
                        None 
                    ).await;
                }
                tracing::info!("Scout Worker: Processed {} pairs, created {} new tokens.", pair_count, new_count);
            },
            Err(e) => {
                tracing::error!("Scout Worker Error: {}", e);
            }
        }

        let interval = state.config.scout_poll_interval_seconds;
        sleep(Duration::from_secs(interval)).await;
    }
}
