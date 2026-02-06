use sqlx::{Pool, MySql};
use apex::config::environment::Config;
use apex::config::db::Database;
use apex::app::create_app;
use tokio::net::TcpListener;
use serde_json::json;

pub struct TestApp {
    pub address: String,
    pub db_pool: Pool<MySql>,
    pub api_client: reqwest::Client,
    pub auth_token: Option<String>,
}

pub async fn spawn_app() -> TestApp {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("Failed to bind random port");
    let port = listener.local_addr().unwrap().port();
    let address = format!("http://127.0.0.1:{}", port);

    let mut config = Config::from_env();
    config.port = port;
    config.database_url = "mysql://apex_user:apex_password@localhost:3306/apex_test".to_string();

    let db = Database::connect(&config.database_url).await.expect("Failed to connect to test database");
    
    // Run migrations on test DB
    sqlx::migrate!("./migrations")
        .run(&db.pool)
        .await
        .expect("Failed to run migrations on test database");

    // Clean database before test
    cleanup_database(&db.pool).await;

    let app = create_app(config.clone(), db.clone());

    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });

    TestApp {
        address,
        db_pool: db.pool,
        api_client: reqwest::Client::new(),
        auth_token: None,
    }
}

pub async fn cleanup_database(pool: &Pool<MySql>) {
    // Order matters due to foreign key constraints
    let _ = sqlx::query("SET FOREIGN_KEY_CHECKS = 0").execute(pool).await;
    let _ = sqlx::query("TRUNCATE TABLE market_snapshots").execute(pool).await;
    let _ = sqlx::query("TRUNCATE TABLE token_candidates").execute(pool).await;
    let _ = sqlx::query("TRUNCATE TABLE users").execute(pool).await;
    let _ = sqlx::query("SET FOREIGN_KEY_CHECKS = 1").execute(pool).await;
}

pub async fn create_authenticated_client(app: &TestApp) -> String {
    use ed25519_dalek::{Signer, SigningKey, VerifyingKey};
    use rand::rngs::OsRng;

    let mut csprng = OsRng;
    let signing_key = SigningKey::generate(&mut csprng);
    let verifying_key = VerifyingKey::from(&signing_key);
    let pubkey_str = bs58::encode(verifying_key.to_bytes()).into_string();

    // Get challenge
    let challenge_response = app.api_client
        .post(&format!("{}/auth/challenge", app.address))
        .json(&json!({ "pubkey": pubkey_str }))
        .send()
        .await
        .expect("Failed to execute request");
    
    let challenge_message = challenge_response.json::<serde_json::Value>().await.unwrap()["message"]
        .as_str().unwrap().to_string();

    // Sign challenge
    let signature = signing_key.sign(challenge_message.as_bytes());
    let signature_str = bs58::encode(signature.to_bytes()).into_string();

    // Login
    let login_response = app.api_client
        .post(&format!("{}/auth/login", app.address))
        .json(&json!({
            "pubkey": pubkey_str,
            "signature": signature_str,
            "message": challenge_message
        }))
        .send()
        .await
        .expect("Failed to execute login request");

    let json_body: serde_json::Value = login_response.json().await.unwrap();
    json_body["token"].as_str().unwrap().to_string()
}

// Helper to create sample token data
pub fn sample_token_data(mint_address: &str, symbol: &str) -> serde_json::Value {
    json!({
        "mint_address": mint_address,
        "symbol": symbol,
        "name": format!("{} Token", symbol),
        "decimals": 9,
        "supply": "1000000000",
        "verified": true
    })
}

// Helper to create sample market snapshot data
pub fn sample_market_snapshot(mint_address: &str, volume_24h: f64, liquidity: f64) -> serde_json::Value {
    json!({
        "mint_address": mint_address,
        "price_usd": 0.5,
        "volume_24h": volume_24h,
        "liquidity": liquidity,
        "price_change_24h": 5.2,
        "market_cap": 500000.0,
        "holder_count": 1500
    })
}
