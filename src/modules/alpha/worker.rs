use std::sync::Arc;
use tokio::time::{sleep, Duration};
use crate::app::AppState;
use crate::services::llm::LLMService;
use crate::modules::auditor::crud as auditor_crud;

pub async fn start_alpha_worker(state: Arc<AppState>) {
    tracing::info!("Starting Alpha (AI) Background Worker...");
    
    // Initialize LLM Service
    let llm_service = LLMService::new(
        state.config.llm_api_key.clone(),
        state.config.llm_model_name.clone()
    );

    loop {
        // Poll for pending audits (Risk Score >= 50, No Decision)
        match auditor_crud::get_pending_alpha_audits(&state.db.pool, 10).await {
            Ok(reports) => {
                if !reports.is_empty() {
                    tracing::info!("Alpha Worker: Analyzing {} pending tokens...", reports.len());
                }

                for report in reports {
                    // We need Token Name/Symbol. 
                    // Currently AuditReport only has mint_address.
                    // We need to fetch Token metadata from `token_candidates` or `market_snapshots`.
                    // Ideally `audit_reports` joins with `token_candidates`.
                    // For now, let's fetch the Token details.
                    
                    // Simple query to get symbol/name (Inline for speed, or add to crud)
                    let token_data = sqlx::query!(
                        "SELECT symbol, name FROM token_candidates WHERE mint_address = ?",
                        report.mint_address
                    )
                    .fetch_optional(&state.db.pool)
                    .await
                    .unwrap_or_default();

                    if let Some(token) = token_data {
                         // Fetch latest Social Sentiment
                         // We use token.symbol or mint_address depending on how we stored it. 
                         // Sentinel stores by symbol effectively now.
                         let social_data = sqlx::query!(
                             "SELECT sentiment_score, tweet_count FROM social_signals WHERE token_address = ? ORDER BY created_at DESC LIMIT 1",
                             token.symbol
                         )
                         .fetch_optional(&state.db.pool)
                         .await
                         .unwrap_or_default();

                         let (sentiment, tweet_count) = if let Some(s) = social_data {
                             (Some(s.sentiment_score), s.tweet_count)
                         } else {
                             (None, None)
                         };

                         match llm_service.analyze_token(&token.symbol, &token.name, report.risk_score, sentiment, tweet_count).await {
                            Ok(analysis) => {
                                tracing::info!("Alpha Decision for {}: {} (Conf: {})", token.symbol, analysis.decision, analysis.confidence);
                                
                                // Save Decision
                                let _ = auditor_crud::update_alpha_decision(
                                    &state.db.pool,
                                    report.id,
                                    &analysis.decision,
                                    analysis.confidence,
                                    &analysis.reasoning
                                ).await;
                            },
                            Err(e) => {
                                tracing::error!("Alpha Analysis Failed for {}: {}", token.symbol, e);
                            }
                        }
                    } else {
                        tracing::warn!("Missing token metadata for mint: {}", report.mint_address);
                    }
                }
            },
            Err(e) => {
                tracing::error!("Alpha Worker Database Error: {}", e);
            }
        }

        sleep(Duration::from_secs(10)).await; // Poll every 10 seconds
    }
}
