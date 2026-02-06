use apex::config::db::Database;
use apex::config::environment::Config;

// Common Solana Token Addresses for Testing
pub const SOL_MINT: &str = "So11111111111111111111111111111111111111112"; // Wrapped SOL
pub const USDC_MINT: &str = "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v"; // USDC

pub struct TestApp {
    pub config: Config,
    pub db: Database,
}

pub async fn setup_test_app() -> TestApp {
    let config = Config::from_env();
    let db = Database::connect(&config.database_url)
        .await
        .expect("Failed to connect to test DB");

    TestApp { config, db }
}
