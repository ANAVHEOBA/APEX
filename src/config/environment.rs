use dotenv::dotenv;
use std::env;

#[derive(Clone)]
pub struct Config {
    pub database_url: String,
    pub jwt_secret: String,
    pub port: u16,
    #[allow(dead_code)]
    pub helius_api_key: String,
    #[allow(dead_code)]
    pub openai_api_key: String,
    
    // Scout Module Configuration
    #[allow(dead_code)]
    pub dexscreener_api_url: String,
    #[allow(dead_code)]
    pub birdeye_api_key: Option<String>,
    #[allow(dead_code)]
    pub birdeye_api_url: String,
    #[allow(dead_code)]
    pub scout_poll_interval_seconds: u64,
    #[allow(dead_code)]
    pub scout_min_volume_threshold: f64,
    #[allow(dead_code)]
    pub scout_min_liquidity_threshold: f64,
    #[allow(dead_code)]
    pub scout_max_tokens_per_request: usize,
    #[allow(dead_code)]
    pub scout_rate_limit_per_minute: u32,
    
    // Auditor Module Configuration (RPC based)
    pub solana_rpc_url: String,

    // Alpha Module Configuration (AI)
    pub llm_api_key: String,
    pub llm_model_name: String,

    // Sniper Module Configuration (Wallet)
    pub wallet_private_key: String, // Byte array as string "[1,2,3,...]"
    pub sniper_enabled: bool,

    // Sentinel Module Configuration (Social Intelligence)
    pub xpoz_api_key: String,
    pub sentinel_enabled: bool,
}

impl Config {
    pub fn from_env() -> Self {
        dotenv().ok();

        Self {
            database_url: env::var("DATABASE_URL").expect("DATABASE_URL must be set"),
            jwt_secret: env::var("JWT_SECRET").expect("JWT_SECRET must be set"),
            port: env::var("PORT")
                .unwrap_or_else(|_| "8080".to_string())
                .parse()
                .expect("PORT must be a number"),
            helius_api_key: env::var("HELIUS_API_KEY").expect("HELIUS_API_KEY must be set"),
            openai_api_key: env::var("OPENAI_API_KEY").expect("OPENAI_API_KEY must be set"),
            
            // Scout Module Configuration
            dexscreener_api_url: env::var("DEXSCREENER_API_URL")
                .unwrap_or_else(|_| "https://api.dexscreener.com/latest/dex".to_string()),
            birdeye_api_key: env::var("BIRDEYE_API_KEY").ok(),
            birdeye_api_url: env::var("BIRDEYE_API_URL")
                .unwrap_or_else(|_| "https://public-api.birdeye.so".to_string()),
            scout_poll_interval_seconds: env::var("SCOUT_POLL_INTERVAL_SECONDS")
                .unwrap_or_else(|_| "60".to_string())
                .parse()
                .expect("SCOUT_POLL_INTERVAL_SECONDS must be a number"),
            scout_min_volume_threshold: env::var("SCOUT_MIN_VOLUME_THRESHOLD")
                .unwrap_or_else(|_| "10000".to_string())
                .parse()
                .expect("SCOUT_MIN_VOLUME_THRESHOLD must be a number"),
            scout_min_liquidity_threshold: env::var("SCOUT_MIN_LIQUIDITY_THRESHOLD")
                .unwrap_or_else(|_| "5000".to_string())
                .parse()
                .expect("SCOUT_MIN_LIQUIDITY_THRESHOLD must be a number"),
            scout_max_tokens_per_request: env::var("SCOUT_MAX_TOKENS_PER_REQUEST")
                .unwrap_or_else(|_| "100".to_string())
                .parse()
                .expect("SCOUT_MAX_TOKENS_PER_REQUEST must be a number"),
            scout_rate_limit_per_minute: env::var("SCOUT_RATE_LIMIT_PER_MINUTE")
                .unwrap_or_else(|_| "30".to_string())
                .parse()
                .expect("SCOUT_RATE_LIMIT_PER_MINUTE must be a number"),
            
            // Auditor Module Configuration
            solana_rpc_url: env::var("SOLANA_RPC_URL").unwrap_or_else(|_| "https://api.mainnet-beta.solana.com".to_string()),

            // Alpha Module Configuration
            llm_api_key: env::var("LLM_API_KEY").unwrap_or_else(|_| "placeholder_key".to_string()),
            llm_model_name: env::var("LLM_MODEL_NAME").unwrap_or_else(|_| "gpt-4o-mini".to_string()),

            // Sniper Module Configuration
            wallet_private_key: env::var("WALLET_PRIVATE_KEY").unwrap_or_else(|_| "[]".to_string()),
            sniper_enabled: env::var("SNIPER_ENABLED").unwrap_or_else(|_| "false".to_string()).parse().unwrap_or(false),

            // Sentinel Module Configuration
            xpoz_api_key: env::var("XPOZ_API_KEY").unwrap_or_else(|_| "placeholder".to_string()).trim().to_string(),
            sentinel_enabled: env::var("SENTINEL_ENABLED").unwrap_or_else(|_| "false".to_string()).parse().unwrap_or(false),
        }
    }
}
