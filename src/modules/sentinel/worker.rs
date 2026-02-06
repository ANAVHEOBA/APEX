use std::sync::Arc;
use std::time::Duration;
use tokio::time;
use crate::config::environment::Config;
use crate::services::xpoz::XpozService;
use crate::services::analysis::SentimentAnalysisService;
use crate::services::error::AppResult;
use sqlx::MySqlPool;

pub struct SentinelWorker {
    config: Config,
    db: MySqlPool,
    xpoz_service: Arc<XpozService>,
    sentiment_service: Arc<SentimentAnalysisService>,
}

impl SentinelWorker {
    pub fn new(
        config: Config, 
        db: MySqlPool,
        xpoz_service: Arc<XpozService>,
        sentiment_service: Arc<SentimentAnalysisService>
    ) -> Self {
        Self {
            config,
            db,
            xpoz_service,
            sentiment_service,
        }
    }

    pub async fn start(&self) {
        if !self.config.sentinel_enabled {
            tracing::info!("Sentinel Module is disabled. Skipping worker start.");
            return;
        }

        tracing::info!("Starting Sentinel Worker...");
        let mut interval = time::interval(Duration::from_secs(300)); // Run every 5 minutes

        loop {
            interval.tick().await;
            if let Err(e) = self.run_cycle().await {
                tracing::error!("Sentinel Worker Cycle Error: {:?}", e);
            }
        }
    }

    async fn run_cycle(&self) -> AppResult<()> {
        tracing::info!("Sentinel Worker: Starting cycle");
        
        // 1. Get Tokens to Scan
        // For now, hardcoded or fetch from DB. 
        // Ideally we fetch from 'scout_tokens' where updated recently?
        // Let's just test with a hardcoded list for now, or fetch high-volume tokens.
        let tokens_to_scan = vec!["$PEPE", "$SOL", "$BONK", "$WIF"]; 

        for token in tokens_to_scan {
            self.process_token(token).await?;
        }

        Ok(())
    }

    async fn process_token(&self, token_symbol: &str) -> AppResult<()> {
        tracing::info!("Sentinel: Processing token {}", token_symbol);
        
        // 2. Fetch Tweets
        let query = format!("{} OR #{}", token_symbol.replace("$", ""), token_symbol.replace("$", ""));
        let tweets = match self.xpoz_service.search_twitter(&query, 10).await {
            Ok(t) => t,
            Err(e) => {
                tracing::error!("Failed to fetch tweets for {}: {:?}", token_symbol, e);
                return Ok(()); // Continue to next token
            }
        };

        if tweets.is_empty() {
             tracing::info!("No tweets found for {}", token_symbol);
             return Ok(());
        }

        // 3. Analyze Sentiment
        let tweet_texts: Vec<String> = tweets.iter().map(|t| t.text.clone()).collect();
        let sentiment = self.sentiment_service.analyze_batch(&tweet_texts).await?;

        // 4. Save to DB
        sqlx::query!(
            r#"
            INSERT INTO social_signals 
            (token_address, sentiment_score, sentiment_confidence, sentiment_reasoning, tweet_count, raw_data)
            VALUES (?, ?, ?, ?, ?, ?)
            "#,
            token_symbol, // Using symbol as address for now, needs real address mapping later
            sentiment.sentiment,
            sentiment.confidence,
            sentiment.reasoning,
            tweets.len() as i32,
            serde_json::to_value(&tweets).unwrap_or_default()
        )
        .execute(&self.db)
        .await
        .map_err(|e| crate::services::error::AppError::DatabaseError(e))?;

        tracing::info!("Sentinel: Saved signal for {} -> {}", token_symbol, sentiment.sentiment);
        
        Ok(())
    }
}

pub async fn start_sentinel_worker(state: Arc<crate::app::AppState>) {
    let xpoz = Arc::new(XpozService::new(state.config.xpoz_api_key.clone()));
    let sentiment = Arc::new(SentimentAnalysisService::new(state.config.llm_api_key.clone()));
    
    let worker = SentinelWorker::new(
        state.config.clone(),
        state.db.pool.clone(),
        xpoz,
        sentiment
    );

    worker.start().await;
}
