use sqlx::{Pool, MySql};
use apex::config::environment::Config;
use apex::config::db::Database;
use apex::app::create_app;
use tokio::net::TcpListener;

pub struct TestApp {
    pub address: String,
    pub db: Database, // Changed from db_pool to match full_pipeline_test expectation
    pub config: Config, // Added config
}

pub async fn setup_test_app() -> TestApp {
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
        db: db.clone(),
        config,
    }
}

pub async fn cleanup_database(pool: &Pool<MySql>) {
    let _ = sqlx::query("SET FOREIGN_KEY_CHECKS = 0").execute(pool).await;
    let _ = sqlx::query("TRUNCATE TABLE audit_reports").execute(pool).await;
    let _ = sqlx::query("TRUNCATE TABLE social_signals").execute(pool).await;
    let _ = sqlx::query("TRUNCATE TABLE market_snapshots").execute(pool).await;
    let _ = sqlx::query("TRUNCATE TABLE token_candidates").execute(pool).await;
    let _ = sqlx::query("TRUNCATE TABLE users").execute(pool).await;
    let _ = sqlx::query("SET FOREIGN_KEY_CHECKS = 1").execute(pool).await;
}
