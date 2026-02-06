use crate::common::{spawn_app, create_authenticated_client, sample_token_data, sample_market_snapshot};

#[tokio::test]
async fn filter_tokens_by_minimum_volume() {
    let app = spawn_app().await;
    let token = create_authenticated_client(&app).await;

    // Create tokens with different volumes
    let tokens = vec![
        ("Token1111111111111111111111111111111111111", "TKN1", 50000.0),
        ("Token2222222222222222222222222222222222222", "TKN2", 150000.0),
        ("Token3333333333333333333333333333333333333", "TKN3", 250000.0),
    ];

    for (mint, symbol, volume) in tokens {
        let token_data = sample_token_data(mint, symbol);
        let _ = app.api_client
            .post(&format!("{}/scout/discover", app.address))
            .header("Authorization", format!("Bearer {}", token))
            .json(&token_data)
            .send()
            .await
            .expect("Failed to create token");

        let snapshot_data = sample_market_snapshot(mint, volume, 100000.0);
        let _ = app.api_client
            .post(&format!("{}/scout/snapshot", app.address))
            .header("Authorization", format!("Bearer {}", token))
            .json(&snapshot_data)
            .send()
            .await
            .expect("Failed to create snapshot");
    }

    // Filter by min_volume > 100000
    let response = app.api_client
        .get(&format!("{}/scout/tokens?min_volume=100000", app.address))
        .header("Authorization", format!("Bearer {}", token))
        .send()
        .await
        .expect("Failed to execute request");

    assert_eq!(200, response.status().as_u16());

    let json_body: serde_json::Value = response.json().await.unwrap();
    let filtered_tokens = json_body["data"].as_array().unwrap();
    
    assert_eq!(filtered_tokens.len(), 2); // Only TKN2 and TKN3
}

#[tokio::test]
async fn filter_tokens_by_minimum_liquidity() {
    let app = spawn_app().await;
    let token = create_authenticated_client(&app).await;

    let tokens = vec![
        ("Token1111111111111111111111111111111111111", "TKN1", 100000.0, 50000.0),
        ("Token2222222222222222222222222222222222222", "TKN2", 100000.0, 150000.0),
        ("Token3333333333333333333333333333333333333", "TKN3", 100000.0, 250000.0),
    ];

    for (mint, symbol, volume, liquidity) in tokens {
        let token_data = sample_token_data(mint, symbol);
        let _ = app.api_client
            .post(&format!("{}/scout/discover", app.address))
            .header("Authorization", format!("Bearer {}", token))
            .json(&token_data)
            .send()
            .await
            .expect("Failed to create token");

        let snapshot_data = sample_market_snapshot(mint, volume, liquidity);
        let _ = app.api_client
            .post(&format!("{}/scout/snapshot", app.address))
            .header("Authorization", format!("Bearer {}", token))
            .json(&snapshot_data)
            .send()
            .await
            .expect("Failed to create snapshot");
    }

    // Filter by min_liquidity > 100000
    let response = app.api_client
        .get(&format!("{}/scout/tokens?min_liquidity=100000", app.address))
        .header("Authorization", format!("Bearer {}", token))
        .send()
        .await
        .expect("Failed to execute request");

    assert_eq!(200, response.status().as_u16());

    let json_body: serde_json::Value = response.json().await.unwrap();
    let filtered_tokens = json_body["data"].as_array().unwrap();
    
    assert_eq!(filtered_tokens.len(), 2);
}

#[tokio::test]
async fn filter_tokens_by_verified_status() {
    let app = spawn_app().await;
    let token = create_authenticated_client(&app).await;

    // Create verified and unverified tokens
    let response = app.api_client
        .post(&format!("{}/scout/discover", app.address))
        .header("Authorization", format!("Bearer {}", token))
        .json(&serde_json::json!({
            "mint_address": "Token1111111111111111111111111111111111111",
            "symbol": "VERIFIED",
            "name": "Verified Token",
            "decimals": 9,
            "supply": "1000000",
            "verified": true
        }))
        .send()
        .await
        .expect("Failed to create token");

    assert_eq!(201, response.status().as_u16());

    let response = app.api_client
        .post(&format!("{}/scout/discover", app.address))
        .header("Authorization", format!("Bearer {}", token))
        .json(&serde_json::json!({
            "mint_address": "Token2222222222222222222222222222222222222",
            "symbol": "UNVERIFIED",
            "name": "Unverified Token",
            "decimals": 9,
            "supply": "1000000",
            "verified": false
        }))
        .send()
        .await
        .expect("Failed to create token");

    assert_eq!(201, response.status().as_u16());

    // Filter verified only
    let response = app.api_client
        .get(&format!("{}/scout/tokens?verified=true", app.address))
        .header("Authorization", format!("Bearer {}", token))
        .send()
        .await
        .expect("Failed to execute request");

    assert_eq!(200, response.status().as_u16());

    let json_body: serde_json::Value = response.json().await.unwrap();
    let filtered_tokens = json_body["data"].as_array().unwrap();
    
    assert_eq!(filtered_tokens.len(), 1);
    assert_eq!(filtered_tokens[0]["symbol"], "VERIFIED");
}

#[tokio::test]
async fn combined_filters() {
    let app = spawn_app().await;
    let token = create_authenticated_client(&app).await;

    let tokens = vec![
        ("Token1111111111111111111111111111111111111", "TKN1", 50000.0, 50000.0, true),
        ("Token2222222222222222222222222222222222222", "TKN2", 150000.0, 200000.0, true),
        ("Token3333333333333333333333333333333333333", "TKN3", 250000.0, 300000.0, false),
    ];

    for (mint, symbol, volume, liquidity, verified) in tokens {
        let _ = app.api_client
            .post(&format!("{}/scout/discover", app.address))
            .header("Authorization", format!("Bearer {}", token))
            .json(&serde_json::json!({
                "mint_address": mint,
                "symbol": symbol,
                "name": format!("{} Token", symbol),
                "decimals": 9,
                "supply": "1000000",
                "verified": verified
            }))
            .send()
            .await
            .expect("Failed to create token");

        let snapshot_data = sample_market_snapshot(mint, volume, liquidity);
        let _ = app.api_client
            .post(&format!("{}/scout/snapshot", app.address))
            .header("Authorization", format!("Bearer {}", token))
            .json(&snapshot_data)
            .send()
            .await
            .expect("Failed to create snapshot");
    }

    // Filter: verified=true AND min_volume=100000 AND min_liquidity=100000
    let response = app.api_client
        .get(&format!("{}/scout/tokens?verified=true&min_volume=100000&min_liquidity=100000", app.address))
        .header("Authorization", format!("Bearer {}", token))
        .send()
        .await
        .expect("Failed to execute request");

    assert_eq!(200, response.status().as_u16());

    let json_body: serde_json::Value = response.json().await.unwrap();
    let filtered_tokens = json_body["data"].as_array().unwrap();
    
    // Only TKN2 meets all criteria
    assert_eq!(filtered_tokens.len(), 1);
    assert_eq!(filtered_tokens[0]["symbol"], "TKN2");
}

#[tokio::test]
async fn sort_tokens_by_volume() {
    let app = spawn_app().await;
    let token = create_authenticated_client(&app).await;

    let tokens = vec![
        ("Token1111111111111111111111111111111111111", "LOW", 50000.0),
        ("Token2222222222222222222222222222222222222", "HIGH", 250000.0),
        ("Token3333333333333333333333333333333333333", "MID", 150000.0),
    ];

    for (mint, symbol, volume) in tokens {
        let token_data = sample_token_data(mint, symbol);
        let _ = app.api_client
            .post(&format!("{}/scout/discover", app.address))
            .header("Authorization", format!("Bearer {}", token))
            .json(&token_data)
            .send()
            .await
            .expect("Failed to create token");

        let snapshot_data = sample_market_snapshot(mint, volume, 100000.0);
        let _ = app.api_client
            .post(&format!("{}/scout/snapshot", app.address))
            .header("Authorization", format!("Bearer {}", token))
            .json(&snapshot_data)
            .send()
            .await
            .expect("Failed to create snapshot");
    }

    // Sort by volume descending
    let response = app.api_client
        .get(&format!("{}/scout/tokens?sort_by=volume&order=desc", app.address))
        .header("Authorization", format!("Bearer {}", token))
        .send()
        .await
        .expect("Failed to execute request");

    assert_eq!(200, response.status().as_u16());

    let json_body: serde_json::Value = response.json().await.unwrap();
    let sorted_tokens = json_body["data"].as_array().unwrap();
    
    assert_eq!(sorted_tokens[0]["symbol"], "HIGH");
    assert_eq!(sorted_tokens[1]["symbol"], "MID");
    assert_eq!(sorted_tokens[2]["symbol"], "LOW");
}
