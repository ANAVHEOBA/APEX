use apex::config::db::Database;
use apex::config::environment::Config;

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

// Common test token for Twitter searches
pub const TEST_TOKEN_SYMBOL: &str = "PEPE";
pub const TEST_TOKEN_NAME: &str = "Pepe";
