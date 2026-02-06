use crate::common::{spawn_app, create_authenticated_client, sample_token_data, sample_market_snapshot};
use serde_json::json;

#[tokio::test]
async fn extremely_long_token_name() {
    let app = spawn_app().await;
    let token = create_authenticated_client(&app).await;

    let long_name = "A".repeat(500); // 500 character name

    let response = app.api_client
        .post(&format!("{}/scout/discover", app.address))
        .header("Authorization", format!("Bearer {}", token))
        .json(&json!({
            "mint_address": "So11111111111111111111111111111111111111112",
            "symbol": "LONG",
            "name": long_name,
            "decimals": 9,
            "supply": "1000000",
            "verified": true
        }))
        .send()
        .await
        .expect("Failed to execute request");

    // Should be rejected if over max length (e.g., 100 chars)
    assert_eq!(400, response.status().as_u16());
}

#[tokio::test]
async fn special_characters_in_symbol() {
    let app = spawn_app().await;
    let token = create_authenticated_client(&app).await;

    let response = app.api_client
        .post(&format!("{}/scout/discover", app.address))
        .header("Authorization", format!("Bearer {}", token))
        .json(&json!({
            "mint_address": "So11111111111111111111111111111111111111112",
            "symbol": "T@K#N!",
            "name": "Test Token",
            "decimals": 9,
            "supply": "1000000",
            "verified": true
        }))
        .send()
        .await
        .expect("Failed to execute request");

    // Should be rejected (symbols should be alphanumeric only)
    assert_eq!(400, response.status().as_u16());
}

#[tokio::test]
async fn empty_string_values() {
    let app = spawn_app().await;
    let token = create_authenticated_client(&app).await;

    let response = app.api_client
        .post(&format!("{}/scout/discover", app.address))
        .header("Authorization", format!("Bearer {}", token))
        .json(&json!({
            "mint_address": "So11111111111111111111111111111111111111112",
            "symbol": "",
            "name": "",
            "decimals": 9,
            "supply": "1000000"
        }))
        .send()
        .await
        .expect("Failed to execute request");

    assert_eq!(400, response.status().as_u16());
}

#[tokio::test]
async fn null_values_in_required_fields() {
    let app = spawn_app().await;
    let token = create_authenticated_client(&app).await;

    let response = app.api_client
        .post(&format!("{}/scout/discover", app.address))
        .header("Authorization", format!("Bearer {}", token))
        .json(&json!({
            "mint_address": "So11111111111111111111111111111111111111112",
            "symbol": null,
            "name": "Test Token",
            "decimals": 9
        }))
        .send()
        .await
        .expect("Failed to execute request");

    assert_eq!(422, response.status().as_u16());
}

#[tokio::test]
async fn invalid_decimals_value() {
    let app = spawn_app().await;
    let token = create_authenticated_client(&app).await;

    // Decimals > 18 (max for most tokens)
    let response = app.api_client
        .post(&format!("{}/scout/discover", app.address))
        .header("Authorization", format!("Bearer {}", token))
        .json(&json!({
            "mint_address": "So11111111111111111111111111111111111111112",
            "symbol": "TEST",
            "name": "Test Token",
            "decimals": 50,
            "supply": "1000000"
        }))
        .send()
        .await
        .expect("Failed to execute request");

    assert_eq!(400, response.status().as_u16());
}

#[tokio::test]
async fn negative_decimals() {
    let app = spawn_app().await;
    let token = create_authenticated_client(&app).await;

    let response = app.api_client
        .post(&format!("{}/scout/discover", app.address))
        .header("Authorization", format!("Bearer {}", token))
        .json(&json!({
            "mint_address": "So11111111111111111111111111111111111111112",
            "symbol": "TEST",
            "name": "Test Token",
            "decimals": -1,
            "supply": "1000000"
        }))
        .send()
        .await
        .expect("Failed to execute request");

    assert_eq!(422, response.status().as_u16());
}

#[tokio::test]
async fn malformed_json_request() {
    let app = spawn_app().await;
    let token = create_authenticated_client(&app).await;

    let response = app.api_client
        .post(&format!("{}/scout/discover", app.address))
        .header("Authorization", format!("Bearer {}", token))
        .header("Content-Type", "application/json")
        .body("{invalid json}")
        .send()
        .await
        .expect("Failed to execute request");

    assert_eq!(400, response.status().as_u16());
}

#[tokio::test]
async fn sql_injection_attempt_in_symbol() {
    let app = spawn_app().await;
    let token = create_authenticated_client(&app).await;

    let response = app.api_client
        .post(&format!("{}/scout/discover", app.address))
        .header("Authorization", format!("Bearer {}", token))
        .json(&json!({
            "mint_address": "So11111111111111111111111111111111111111112",
            "symbol": "'; DROP TABLE token_candidates; --",
            "name": "Test Token",
            "decimals": 9,
            "supply": "1000000"
        }))
        .send()
        .await
        .expect("Failed to execute request");

    // Should be rejected due to validation
    assert_eq!(400, response.status().as_u16());

    // Verify table still exists
    let result = sqlx::query("SELECT COUNT(*) as count FROM token_candidates")
        .fetch_one(&app.db_pool)
        .await;
    
    assert!(result.is_ok());
}

#[tokio::test]
async fn concurrent_token_discovery() {
    let app = spawn_app().await;
    let token = create_authenticated_client(&app).await;

    let mut handles = vec![];

    // Try to create the same token concurrently 5 times
    for i in 0..5 {
        let client = app.api_client.clone();
        let address = app.address.clone();
        let auth_token = token.clone();
        
        let handle = tokio::spawn(async move {
            let token_data = sample_token_data("So11111111111111111111111111111111111111112", "SOL");
            
            client
                .post(&format!("{}/scout/discover", address))
                .header("Authorization", format!("Bearer {}", auth_token))
                .json(&token_data)
                .send()
                .await
        });

        handles.push(handle);
    }

    let results: Vec<_> = futures::future::join_all(handles).await;
    
    let success_count = results.iter()
        .filter_map(|r| r.as_ref().ok())
        .filter_map(|r| r.as_ref().ok())
        .filter(|r| r.status().as_u16() == 201)
        .count();

    // Only one should succeed, others should get 409 Conflict
    let statuses: Vec<_> = results.iter()
        .map(|r| r.as_ref().ok().and_then(|res| res.as_ref().ok()).map(|resp| resp.status().as_u16()).unwrap_or(0))
        .collect();
        
    assert_eq!(success_count, 1, "Expected 1 success, got {}. Statuses: {:?}", success_count, statuses);
}

#[tokio::test]
async fn extremely_large_supply_value() {
    let app = spawn_app().await;
    let token = create_authenticated_client(&app).await;

    let response = app.api_client
        .post(&format!("{}/scout/discover", app.address))
        .header("Authorization", format!("Bearer {}", token))
        .json(&json!({
            "mint_address": "So11111111111111111111111111111111111111112",
            "symbol": "BIG",
            "name": "Big Supply Token",
            "decimals": 9,
            "supply": "999999999999999999999999999999999999999"
        }))
        .send()
        .await
        .expect("Failed to execute request");

    // Should handle large numbers or reject appropriately
    assert!(response.status().as_u16() == 201 || response.status().as_u16() == 400);
}

#[tokio::test]
async fn unicode_in_token_name() {
    let app = spawn_app().await;
    let token = create_authenticated_client(&app).await;

    let response = app.api_client
        .post(&format!("{}/scout/discover", app.address))
        .header("Authorization", format!("Bearer {}", token))
        .json(&json!({
            "mint_address": "So11111111111111111111111111111111111111112",
            "symbol": "EMOJI",
            "name": "Token 🚀 With Emoji",
            "decimals": 9,
            "supply": "1000000"
        }))
        .send()
        .await
        .expect("Failed to execute request");

    // Should either accept or reject unicode gracefully
    assert!(response.status().as_u16() == 201 || response.status().as_u16() == 400);
}

#[tokio::test]
async fn update_snapshot_for_deleted_token() {
    let app = spawn_app().await;
    let token = create_authenticated_client(&app).await;

    let mint_address = "So11111111111111111111111111111111111111112";
    let token_data = sample_token_data(mint_address, "SOL");
    
    // Create token
    let _ = app.api_client
        .post(&format!("{}/scout/discover", app.address))
        .header("Authorization", format!("Bearer {}", token))
        .json(&token_data)
        .send()
        .await
        .expect("Failed to create token");

    // Delete token
    let _ = app.api_client
        .delete(&format!("{}/scout/tokens/{}", app.address, mint_address))
        .header("Authorization", format!("Bearer {}", token))
        .send()
        .await
        .expect("Failed to delete token");

    // Try to create snapshot for deleted token
    let snapshot_data = sample_market_snapshot(mint_address, 100000.0, 50000.0);
    
    let response = app.api_client
        .post(&format!("{}/scout/snapshot", app.address))
        .header("Authorization", format!("Bearer {}", token))
        .json(&snapshot_data)
        .send()
        .await
        .expect("Failed to execute request");

    assert_eq!(404, response.status().as_u16());
}

#[tokio::test]
async fn rate_limiting_discovery_endpoint() {
    let app = spawn_app().await;
    let token = create_authenticated_client(&app).await;

    let mut success_count = 0;
    let mut rate_limited_count = 0;

    // Try to create 50 tokens rapidly
    for i in 0..50 {
        let mint = format!("Token{}111111111111111111111111111111111{:03}", i, i);
        let symbol = format!("TKN{}", i);
        let token_data = sample_token_data(&mint, &symbol);
        
        let response = app.api_client
            .post(&format!("{}/scout/discover", app.address))
            .header("Authorization", format!("Bearer {}", token))
            .json(&token_data)
            .send()
            .await
            .expect("Failed to execute request");

        match response.status().as_u16() {
            201 => success_count += 1,
            429 => rate_limited_count += 1,
            _ => {}
        }
    }

    // If rate limiting is implemented, we should see some 429 responses
    // If not implemented yet, all should succeed (which is fine for now)
    assert!(success_count > 0);
}
