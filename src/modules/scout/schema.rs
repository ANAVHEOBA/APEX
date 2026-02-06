use serde::{Deserialize, Serialize};
use rust_decimal::Decimal;
use sqlx::FromRow;

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct TokenWithSnapshot {
    pub mint_address: String,
    pub symbol: String,
    pub name: String,
    pub decimals: u8,
    pub verified: bool,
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
}

#[derive(Debug, Serialize)]
pub struct TokenResponse {
    pub mint_address: String,
    pub symbol: String,
}
#[derive(Debug, Deserialize)]
pub struct CreateTokenRequest {
    pub mint_address: String,
    pub symbol: String,
    pub name: String,
    pub decimals: u8,
    pub supply: Option<String>,
    pub verified: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct CreateSnapshotRequest {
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
}

#[derive(Debug, Deserialize)]
pub struct TokenFilterParams {
    pub min_volume: Option<Decimal>,
    pub min_liquidity: Option<Decimal>,
    pub verified: Option<bool>,
    pub sort_by: Option<String>, // "volume", "liquidity", "time"
    pub order: Option<String>,   // "asc", "desc"
    pub page: Option<u64>,
    pub limit: Option<u64>,
}

#[derive(Debug, Serialize)]
pub struct TokenListResponse<T> {
    pub data: Vec<T>,
    pub pagination: PaginationMeta,
}

#[derive(Debug, Serialize)]
pub struct PaginationMeta {
    pub page: u64,
    pub limit: u64,
    pub total: u64,
    pub total_pages: u64,
}
