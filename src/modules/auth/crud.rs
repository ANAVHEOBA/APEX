use sqlx::{MySql, Pool};
use crate::modules::auth::model::User;

pub async fn find_user_by_pubkey(pool: &Pool<MySql>, pubkey: &str) -> anyhow::Result<Option<User>> {
    let user = sqlx::query_as::<_, User>(
        "SELECT id, pubkey, created_at, last_login, role FROM users WHERE pubkey = ?"
    )
    .bind(pubkey)
    .fetch_optional(pool)
    .await?;

    Ok(user)
}

pub async fn create_user(pool: &Pool<MySql>, pubkey: &str) -> anyhow::Result<u64> {
    let result = sqlx::query(
        "INSERT INTO users (pubkey, role) VALUES (?, 'user')"
    )
    .bind(pubkey)
    .execute(pool)
    .await?;

    Ok(result.last_insert_id())
}

pub async fn update_last_login(pool: &Pool<MySql>, pubkey: &str) -> anyhow::Result<()> {
    sqlx::query(
        "UPDATE users SET last_login = CURRENT_TIMESTAMP WHERE pubkey = ?"
    )
    .bind(pubkey)
    .execute(pool)
    .await?;

    Ok(())
}