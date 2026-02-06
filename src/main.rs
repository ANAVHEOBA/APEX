use apex::config::environment::Config;
use apex::config::db::Database;
use apex::app;
use std::net::SocketAddr;
use tracing_subscriber;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();
    let config = Config::from_env();
    let db = Database::connect(&config.database_url).await?;

    sqlx::migrate!("./migrations")
        .run(&db.pool)
        .await?;

    let app = app::create_app(config.clone(), db);
    let addr = SocketAddr::from(([0, 0, 0, 0], config.port));
    tracing::info!("APEX Elite Squad Backend listening on {}", addr);
    
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
