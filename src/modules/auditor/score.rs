use crate::services::solana::TokenSecurityInfo;
use rust_decimal::Decimal;
use rust_decimal::prelude::FromPrimitive;

/// Calculates the APEX Safety Score (0-100)
/// 
/// Formula:
/// Base: 100
/// -50: Mint Authority Enabled
/// -30: Freeze Authority Enabled
/// -20: Liquidity < $1,000 USD
pub fn calculate_apex_safety_score(
    sec_info: &TokenSecurityInfo,
    liquidity_usd: Decimal,
) -> i32 {
    let mut risk_score = 100;

    // A. Critical Authority Penalties
    let is_mintable = sec_info.mint_authority.is_some();
    let is_freezable = sec_info.freeze_authority.is_some();

    if is_mintable {
        risk_score -= 50;
    }
    if is_freezable {
        risk_score -= 30;
    }

    // B. Liquidity Penalties
    let low_liq_threshold = Decimal::from_i32(1000).unwrap();
    if liquidity_usd < low_liq_threshold {
         risk_score -= 20;
    }

    // C. Clamp Score
    if risk_score < 0 { 
        risk_score = 0; 
    }

    risk_score
}
