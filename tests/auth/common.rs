use sqlx::{Pool, MySql};
use apex::config::environment::Config;
use apex::config::db::Database;
use apex::app::create_app;
use tokio::net::TcpListener;

pub struct TestApp {
    pub address: String,
    pub db_pool: Pool<MySql>,
    pub api_client: reqwest::Client,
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
    sqlx::query("TRUNCATE TABLE users")
        .execute(&db.pool)
        .await
        .expect("Failed to truncate users table");

    let app = create_app(config.clone(), db.clone());

    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });

    TestApp {
        address,
        db_pool: db.pool,
        api_client: reqwest::Client::new(),
    }
}
