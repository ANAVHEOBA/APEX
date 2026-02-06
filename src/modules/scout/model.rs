use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct TokenCandidate {
    pub id: Option<u64>,
    pub mint_address: String,
    pub symbol: String,
    pub name: String,
    pub decimals: u8,
    pub supply: Option<String>,
    pub verified: bool,
    pub discovered_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct MarketSnapshot {
    pub id: Option<u64>,
    pub mint_address: String,
    #[serde(with = "rust_decimal::serde::float")]
    pub price_usd: Decimal,
    #[serde(with = "rust_decimal::serde::float")]
    pub volume_24h: Decimal,
    #[serde(with = "rust_decimal::serde::float")]
    pub liquidity: Decimal,
    #[serde(with = "rust_decimal::serde::float_option")]
    pub price_change_24h: Option<Decimal>,
    #[serde(with = "rust_decimal::serde::float_option")]
    pub market_cap: Option<Decimal>,
    pub holder_count: Option<i64>,
    pub snapshot_at: DateTime<Utc>,
}
