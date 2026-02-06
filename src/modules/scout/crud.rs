use sqlx::{MySql, Pool};
use crate::modules::scout::model::{TokenCandidate, MarketSnapshot};
use crate::services::error::{AppResult, AppError};
use rust_decimal::Decimal;

pub async fn create_token_candidate(
    pool: &Pool<MySql>,
    mint_address: &str,
    symbol: &str,
    name: &str,
    decimals: u8,
    supply: Option<String>,
    verified: bool,
) -> AppResult<u64> {
    let result = sqlx::query!(
        r#"
        INSERT INTO token_candidates (mint_address, symbol, name, decimals, supply, verified)
        VALUES (?, ?, ?, ?, ?, ?)
        "#,
        mint_address,
        symbol,
        name,
        decimals,
        supply,
        verified
    )
    .execute(pool)
    .await
    .map_err(|e| {
        // Handle unique constraint violation (duplicate mint)
        if e.to_string().contains("Duplicate entry") {
            AppError::Conflict(format!("Token with mint address {} already exists", mint_address))
        } else {
            AppError::DatabaseError(e)
        }
    })?;

    Ok(result.last_insert_id())
}

pub async fn get_token_by_mint(pool: &Pool<MySql>, mint_address: &str) -> AppResult<Option<TokenCandidate>> {
    let token = sqlx::query_as!(
        TokenCandidate,
        r#"
        SELECT id, mint_address, symbol, name, decimals, supply, verified as "verified!: bool", discovered_at as "discovered_at!"
        FROM token_candidates
        WHERE mint_address = ?
        "#,
        mint_address
    )
    .fetch_optional(pool)
    .await
    .map_err(AppError::DatabaseError)?;

    Ok(token)
}

pub async fn create_market_snapshot(
    pool: &Pool<MySql>,
    mint_address: &str,
    price_usd: Decimal,
    volume_24h: Decimal,
    liquidity: Decimal,
    price_change_24h: Option<Decimal>,
    market_cap: Option<Decimal>,
    holder_count: Option<i64>,
) -> AppResult<u64> {
    let result = sqlx::query!(
        r#"
        INSERT INTO market_snapshots (mint_address, price_usd, volume_24h, liquidity, price_change_24h, market_cap, holder_count)
        VALUES (?, ?, ?, ?, ?, ?, ?)
        "#,
        mint_address,
        price_usd,
        volume_24h,
        liquidity,
        price_change_24h,
        market_cap,
        holder_count
    )
    .execute(pool)
    .await
    .map_err(AppError::DatabaseError)?;

    Ok(result.last_insert_id())
}

pub async fn get_latest_snapshot(pool: &Pool<MySql>, mint_address: &str) -> AppResult<Option<MarketSnapshot>> {
    let snapshot = sqlx::query_as!(
        MarketSnapshot,
        r#"
        SELECT id, mint_address, price_usd, volume_24h, liquidity, price_change_24h, market_cap, holder_count as "holder_count!: Option<i64>", snapshot_at as "snapshot_at!"
        FROM market_snapshots
        WHERE mint_address = ?
        ORDER BY snapshot_at DESC, id DESC
        LIMIT 1
        "#,
        mint_address
    )
    .fetch_optional(pool)
    .await
    .map_err(AppError::DatabaseError)?;

    Ok(snapshot)
}

pub async fn get_snapshot_history(
    pool: &Pool<MySql>, 
    mint_address: &str, 
    limit: u64
) -> AppResult<Vec<MarketSnapshot>> {
    let snapshots = sqlx::query_as!(
        MarketSnapshot,
        r#"
        SELECT id, mint_address, price_usd, volume_24h, liquidity, price_change_24h, market_cap, holder_count as "holder_count!: Option<i64>", snapshot_at as "snapshot_at!"
        FROM market_snapshots
        WHERE mint_address = ?
        ORDER BY snapshot_at DESC, id DESC
        LIMIT ?
        "#,
        mint_address,
        limit
    )
    .fetch_all(pool)
    .await
    .map_err(AppError::DatabaseError)?;

    Ok(snapshots)
}

pub async fn get_filtered_tokens(
    pool: &Pool<MySql>,
    min_volume: Option<Decimal>,
    min_liquidity: Option<Decimal>,
    verified_only: Option<bool>,
    sort_by: Option<String>,
    order: Option<String>,
    limit: u64,
    offset: u64,
) -> AppResult<(Vec<crate::modules::scout::schema::TokenWithSnapshot>, u64)> {
    
    // Build WHERE conditions
    let mut where_conditions = Vec::new();
    
    if let Some(_) = min_volume {
        where_conditions.push("s.volume_24h >= ?");
    }
    
    if let Some(_) = min_liquidity {
        where_conditions.push("s.liquidity >= ?");
    }
    
    if let Some(ver) = verified_only {
        if ver {
            where_conditions.push("t.verified = TRUE");
        }
    }
    
    let where_clause = if where_conditions.is_empty() {
        String::new()
    } else {
        format!("WHERE {}", where_conditions.join(" AND "))
    };
    
    // Sort
    let sort_col = match sort_by.as_deref() {
        Some("volume") => "s.volume_24h",
        Some("liquidity") => "s.liquidity",
        _ => "t.discovered_at" 
    };
    
    let sort_dir = match order.as_deref() {
        Some("asc") => "ASC",
        _ => "DESC"
    };
    
    // Build complete query with LEFT JOIN to include tokens without snapshots
    let query = format!(
        r#"
        SELECT 
            t.mint_address, 
            t.symbol, 
            t.name, 
            t.decimals, 
            t.verified,
            COALESCE(s.price_usd, 0) as price_usd, 
            COALESCE(s.volume_24h, 0) as volume_24h, 
            COALESCE(s.liquidity, 0) as liquidity, 
            s.price_change_24h, 
            s.market_cap
        FROM token_candidates t
        LEFT JOIN (
            SELECT m1.*
            FROM market_snapshots m1
            INNER JOIN (
                SELECT mint_address, MAX(snapshot_at) as max_date
                FROM market_snapshots
                GROUP BY mint_address
            ) m2 ON m1.mint_address = m2.mint_address AND m1.snapshot_at = m2.max_date
        ) s ON t.mint_address = s.mint_address
        {}
        ORDER BY {} {}
        LIMIT {} OFFSET {}
        "#,
        where_clause, sort_col, sort_dir, limit, offset
    );

    // Execute with dynamic binding based on filter params
    let mut query_builder = sqlx::query_as::<_, crate::modules::scout::schema::TokenWithSnapshot>(&query);
    
    if let Some(vol) = min_volume {
        query_builder = query_builder.bind(vol);
    }
    if let Some(liq) = min_liquidity {
        query_builder = query_builder.bind(liq);
    }
    
    let tokens = query_builder
        .fetch_all(pool)
        .await
        .map_err(AppError::DatabaseError)?;

    // Get Total Count
    let total_query = format!(
        "SELECT COUNT(*) FROM token_candidates t LEFT JOIN market_snapshots s ON t.mint_address = s.mint_address {}",
        where_clause
    );
    
    let mut count_query = sqlx::query_as::<_, (i64,)>(&total_query);
    if let Some(vol) = min_volume {
        count_query = count_query.bind(vol);
    }
    if let Some(liq) = min_liquidity {
        count_query = count_query.bind(liq);
    }
    
    let total: (i64,) = count_query
        .fetch_one(pool)
        .await
        .map_err(AppError::DatabaseError)?;

    Ok((tokens, total.0 as u64))
}

pub async fn delete_token(pool: &Pool<MySql>, mint_address: &str) -> AppResult<()> {
    let result = sqlx::query!("DELETE FROM token_candidates WHERE mint_address = ?", mint_address)
        .execute(pool)
        .await
        .map_err(AppError::DatabaseError)?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("Token {} not found", mint_address)));
    }

    Ok(())
}
