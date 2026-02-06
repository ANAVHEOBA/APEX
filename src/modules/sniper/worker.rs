use std::sync::Arc;
use tokio::time::{sleep, Duration};
use crate::app::AppState;
use crate::services::jupiter::JupiterService;
use crate::modules::auditor::crud as auditor_crud;
use solana_sdk::signature::{Keypair, Signer};
use solana_client::nonblocking::rpc_client::RpcClient;

pub async fn start_sniper_worker(state: Arc<AppState>) {
    tracing::info!("Starting Sniper (Execution Engine) Background Worker...");

    // Safety Check
    if !state.config.sniper_enabled {
        tracing::warn!("Sniper is DISABLED. Set SNIPER_ENABLED=true in .env to activate.");
        return;
    }

    // Parse Wallet Keypair
    let wallet_bytes: Vec<u8> = match parse_wallet_key(&state.config.wallet_private_key) {
        Ok(bytes) => bytes,
        Err(e) => {
            tracing::error!("Failed to parse WALLET_PRIVATE_KEY: {}", e);
            return;
        }
    };

    if wallet_bytes.len() != 64 {
        tracing::error!("Invalid wallet key length: expected 64 bytes, got {}", wallet_bytes.len());
        return;
    }

    let mut key_array = [0u8; 64];
    key_array.copy_from_slice(&wallet_bytes);
    
    let wallet = match Keypair::try_from(&key_array[..]) {
        Ok(kp) => kp,
        Err(e) => {
            tracing::error!("Invalid wallet keypair: {:?}", e);
            return;
        }
    };

    tracing::info!("Sniper Wallet: {}", wallet.pubkey());

    // Initialize Services
    let jupiter = JupiterService::new();
    let rpc_client = RpcClient::new(state.config.solana_rpc_url.clone());

    // Main Loop
    loop {
        // Poll for CONFIRMED BUY decisions
        match auditor_crud::get_confirmed_buys(&state.db.pool, 10).await {
            Ok(reports) => {
                for report in reports {
                    tracing::info!("🎯 Executing trade for mint: {}", report.mint_address);

                    // Fetch token metadata for logging
                    let token = sqlx::query!(
                        "SELECT symbol, name FROM token_candidates WHERE mint_address = ?",
                        report.mint_address
                    )
                    .fetch_optional(&state.db.pool)
                    .await
                    .ok()
                    .flatten();

                    let symbol = token.as_ref().map(|t| t.symbol.as_str()).unwrap_or("UNKNOWN");

                    // Get Quote (0.01 SOL for now - make configurable later)
                    let sol_mint = "So11111111111111111111111111111111111111112";
                    let amount_lamports = 10_000_000u64; // 0.01 SOL

                    match jupiter.get_quote(sol_mint, &report.mint_address, amount_lamports).await {
                        Ok(quote) => {
                            tracing::info!("Quote for {}: {} SOL -> {} tokens", symbol, amount_lamports, quote.out_amount);

                            // Execute Swap
                            match jupiter.execute_swap(&quote, &wallet, &rpc_client).await {
                                Ok(signature) => {
                                    tracing::info!("✅ Swap executed for {}: {}", symbol, signature);
                                    
                                    // TODO: Save trade to database
                                    // For now, just mark as processed by updating alpha_decision
                                    let _ = sqlx::query!(
                                        "UPDATE audit_reports SET alpha_decision = 'EXECUTED' WHERE id = ?",
                                        report.id
                                    )
                                    .execute(&state.db.pool)
                                    .await;
                                },
                                Err(e) => {
                                    tracing::error!("Failed to execute swap for {}: {}", symbol, e);
                                }
                            }
                        },
                        Err(e) => {
                            tracing::error!("Failed to get quote for {}: {}", symbol, e);
                        }
                    }

                    // Rate limit to avoid spamming
                    sleep(Duration::from_secs(2)).await;
                }
            },
            Err(e) => {
                tracing::error!("Sniper Worker DB Error: {}", e);
            }
        }

        // Poll every 30 seconds
        sleep(Duration::from_secs(30)).await;
    }
}

/// Parse wallet private key from .env format "[1,2,3,...]"
fn parse_wallet_key(key_str: &str) -> Result<Vec<u8>, String> {
    let trimmed = key_str.trim();
    if !trimmed.starts_with('[') || !trimmed.ends_with(']') {
        return Err("Key must be in format [1,2,3,...]".to_string());
    }

    let inner = &trimmed[1..trimmed.len() - 1];
    let bytes: Result<Vec<u8>, _> = inner
        .split(',')
        .map(|s| s.trim().parse::<u8>())
        .collect();

    bytes.map_err(|e| format!("Failed to parse byte: {}", e))
}
