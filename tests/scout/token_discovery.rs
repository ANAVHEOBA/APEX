use crate::common::{spawn_app, create_authenticated_client, sample_token_data};
use serde_json::json;
use sqlx::Row;

#[tokio::test]
async fn discover_new_token_success() {
    let app = spawn_app().await;
    let token = create_authenticated_client(&app).await;

    let token_data = sample_token_data("So11111111111111111111111111111111111111112", "SOL");

    let response = app.api_client
        .post(&format!("{}/scout/discover", app.address))
        .header("Authorization", format!("Bearer {}", token))
        .json(&token_data)
        .send()
        .await
        .expect("Failed to execute request");

    assert_eq!(201, response.status().as_u16());

    let json_body: serde_json::Value = response.json().await.unwrap();
    assert_eq!(json_body["mint_address"], "So11111111111111111111111111111111111111112");
    assert_eq!(json_body["symbol"], "SOL");
    
    // Verify saved to database
    let saved_token = sqlx::query("SELECT mint_address, symbol FROM token_candidates WHERE mint_address = ?")
        .bind("So11111111111111111111111111111111111111112")
        .fetch_one(&app.db_pool)
        .await
        .expect("Failed to fetch token");

    let mint: String = saved_token.get("mint_address");
    let symbol: String = saved_token.get("symbol");
    
    assert_eq!(mint, "So11111111111111111111111111111111111111112");
    assert_eq!(symbol, "SOL");
}

#[tokio::test]
async fn discover_token_unauthenticated() {
    let app = spawn_app().await;
    let token_data = sample_token_data("So11111111111111111111111111111111111111112", "SOL");

    let response = app.api_client
        .post(&format!("{}/scout/discover", app.address))
        .json(&token_data)
        .send()
        .await
        .expect("Failed to execute request");

    assert_eq!(401, response.status().as_u16());
}

#[tokio::test]
async fn discover_duplicate_token_returns_conflict() {
    let app = spawn_app().await;
    let token = create_authenticated_client(&app).await;

    let token_data = sample_token_data("So11111111111111111111111111111111111111112", "SOL");

    // First insert
    let _ = app.api_client
        .post(&format!("{}/scout/discover", app.address))
        .header("Authorization", format!("Bearer {}", token))
        .json(&token_data)
        .send()
        .await
        .expect("Failed to execute request");

    // Duplicate insert
    let response = app.api_client
        .post(&format!("{}/scout/discover", app.address))
        .header("Authorization", format!("Bearer {}", token))
        .json(&token_data)
        .send()
        .await
        .expect("Failed to execute request");

    assert_eq!(409, response.status().as_u16());
}

#[tokio::test]
async fn discover_token_invalid_mint_address() {
    let app = spawn_app().await;
    let token = create_authenticated_client(&app).await;

    let response = app.api_client
        .post(&format!("{}/scout/discover", app.address))
        .header("Authorization", format!("Bearer {}", token))
        .json(&json!({
            "mint_address": "invalid_address",
            "symbol": "INVALID",
            "name": "Invalid Token",
            "decimals": 9
        }))
        .send()
        .await
        .expect("Failed to execute request");

    assert_eq!(400, response.status().as_u16());
}

#[tokio::test]
async fn discover_token_missing_required_fields() {
    let app = spawn_app().await;
    let token = create_authenticated_client(&app).await;

    let response = app.api_client
        .post(&format!("{}/scout/discover", app.address))
        .header("Authorization", format!("Bearer {}", token))
        .json(&json!({
            "mint_address": "So11111111111111111111111111111111111111112"
            // Missing symbol, name, etc.
        }))
        .send()
        .await
        .expect("Failed to execute request");

    assert_eq!(422, response.status().as_u16());
}

#[tokio::test]
async fn get_all_discovered_tokens() {
    let app = spawn_app().await;
    let token = create_authenticated_client(&app).await;

    // Insert multiple tokens
    let tokens = vec![
        sample_token_data("So11111111111111111111111111111111111111112", "SOL"),
        sample_token_data("EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v", "USDC"),
        sample_token_data("Es9vMFrzaCERmJfrF4H2FYD4KCoNkY11McCe8BenwNYB", "USDT"),
    ];

    for token_data in tokens {
        let _ = app.api_client
            .post(&format!("{}/scout/discover", app.address))
            .header("Authorization", format!("Bearer {}", token))
            .json(&token_data)
            .send()
            .await
            .expect("Failed to execute request");
    }

    // Get all tokens
    let response = app.api_client
        .get(&format!("{}/scout/tokens", app.address))
        .header("Authorization", format!("Bearer {}", token))
        .send()
        .await
        .expect("Failed to execute request");

    assert_eq!(200, response.status().as_u16());

    let json_body: serde_json::Value = response.json().await.unwrap();
    let tokens_list = json_body["data"].as_array().unwrap();
    
    assert_eq!(tokens_list.len(), 3);
}
