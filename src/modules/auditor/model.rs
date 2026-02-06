use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use rust_decimal::Decimal;
use chrono::{DateTime, Utc};

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct AuditReport {
    pub id: u64,
    pub mint_address: String,
    pub risk_score: i32,
    pub is_mintable: bool,
    pub is_freezable: bool,
    pub is_lp_locked: bool,
    pub top_holders_percent: Option<Decimal>,
    pub audited_at: DateTime<Utc>,
    
    // Alpha Module Fields
    pub alpha_decision: Option<String>, // ENUM pending/buy/pass/reject
    pub alpha_confidence: Option<i32>,
    pub alpha_reasoning: Option<String>,
}
