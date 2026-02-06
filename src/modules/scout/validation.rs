use crate::modules::scout::schema::{CreateTokenRequest, CreateSnapshotRequest};
use crate::services::error::AppError;
use rust_decimal::Decimal;
use regex::Regex;
use std::sync::OnceLock;

static SYMBOL_REGEX: OnceLock<Regex> = OnceLock::new();

pub fn get_symbol_regex() -> &'static Regex {
    SYMBOL_REGEX.get_or_init(|| Regex::new(r"^[a-zA-Z0-9$]+$").unwrap())
}

pub fn validate_token_request(req: &CreateTokenRequest) -> Result<(), AppError> {
    // 1. Validate Mint Address (Solana addresses are base58, usually 32-44 chars)
    if req.mint_address.len() < 32 || req.mint_address.len() > 44 {
        return Err(AppError::BadRequest("Invalid mint address length".to_string()));
    }

    // 2. Validate Symbol (Alphanumeric, reasonable length)
    if req.symbol.is_empty() || req.symbol.len() > 20 {
        return Err(AppError::BadRequest("Symbol must be between 1 and 20 characters".to_string()));
    }
    
    if !get_symbol_regex().is_match(&req.symbol) {
        return Err(AppError::BadRequest("Symbol contains invalid characters".to_string()));
    }

    // 3. Validate Name (Reasonable length)
    if req.name.is_empty() {
        return Err(AppError::BadRequest("Name cannot be empty".to_string()));
    }
    if req.name.len() > 100 {
        return Err(AppError::BadRequest("Name too long (max 100 chars)".to_string()));
    }

    // 4. Validate Decimals
    if req.decimals > 18 { // Most tokens are 6 or 9. 18 is EVM standard. >18 is rare/weird.
        return Err(AppError::BadRequest("Decimals cannot exceed 18".to_string()));
    }
    // u8 cannot be negative, so we don't need to check < 0

    // 5. Validate Supply if present (Length check only for string)
    if let Some(supply) = &req.supply {
        if supply.len() > 80 { // Large number string
             return Err(AppError::BadRequest("Supply value too large/long".to_string()));
        }
    }

    Ok(())
}

pub fn validate_market_snapshot(req: &CreateSnapshotRequest) -> Result<(), AppError> {
    if req.price_usd < Decimal::ZERO {
        return Err(AppError::BadRequest("Price cannot be negative".to_string()));
    }
    if req.volume_24h < Decimal::ZERO {
        return Err(AppError::BadRequest("Volume cannot be negative".to_string()));
    }
    if req.liquidity < Decimal::ZERO {
         return Err(AppError::BadRequest("Liquidity cannot be negative".to_string()));
    }
    
    // Warning/Check for zero liquidity?
    // Tests might expect success on zero, so we allow 0.

    Ok(())
}
