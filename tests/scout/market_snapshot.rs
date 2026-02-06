use crate::common::{spawn_app, create_authenticated_client, sample_token_data, sample_market_snapshot};
use serde_json::json;

#[tokio::test]
async fn create_market_snapshot_success() {
    let app = spawn_app().await;
    let token = create_authenticated_client(&app).await;

    // First create a token
    let mint_address = "So11111111111111111111111111111111111111112";
    let token_data = sample_token_data(mint_address, "SOL");
    
    let _ = app.api_client
        .post(&format!("{}/scout/discover", app.address))
        .header("Authorization", format!("Bearer {}", token))
        .json(&token_data)
        .send()
        .await
        .expect("Failed to create token");

    // Create market snapshot
    let snapshot_data = sample_market_snapshot(mint_address, 1000000.0, 500000.0);

    let response = app.api_client
        .post(&format!("{}/scout/snapshot", app.address))
        .header("Authorization", format!("Bearer {}", token))
        .json(&snapshot_data)
        .send()
        .await
        .expect("Failed to execute request");

    assert_eq!(201, response.status().as_u16());

    let json_body: serde_json::Value = response.json().await.unwrap();
    assert_eq!(json_body["mint_address"], mint_address);
    assert_eq!(json_body["volume_24h"], 1000000.0);
    assert_eq!(json_body["liquidity"], 500000.0);
}

#[tokio::test]
async fn create_snapshot_for_nonexistent_token() {
    let app = spawn_app().await;
    let token = create_authenticated_client(&app).await;

    let mint_address = "NonExistent1111111111111111111111111111111";
    let snapshot_data = sample_market_snapshot(mint_address, 1000000.0, 500000.0);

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
async fn get_latest_snapshot_for_token() {
    let app = spawn_app().await;
    let token = create_authenticated_client(&app).await;

    let mint_address = "So11111111111111111111111111111111111111112";
    let token_data = sample_token_data(mint_address, "SOL");
    
    let _ = app.api_client
        .post(&format!("{}/scout/discover", app.address))
        .header("Authorization", format!("Bearer {}", token))
        .json(&token_data)
        .send()
        .await
        .expect("Failed to create token");

    // Create multiple snapshots with different volumes
    for volume in [100000.0, 200000.0, 300000.0] {
        let snapshot_data = sample_market_snapshot(mint_address, volume, 500000.0);
        let _ = app.api_client
            .post(&format!("{}/scout/snapshot", app.address))
            .header("Authorization", format!("Bearer {}", token))
            .json(&snapshot_data)
            .send()
            .await
            .expect("Failed to create snapshot");
        
        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
    }

    // Get latest snapshot
    let response = app.api_client
        .get(&format!("{}/scout/snapshot/{}", app.address, mint_address))
        .header("Authorization", format!("Bearer {}", token))
        .send()
        .await
        .expect("Failed to execute request");

    assert_eq!(200, response.status().as_u16());

    let json_body: serde_json::Value = response.json().await.unwrap();
    assert_eq!(json_body["volume_24h"], 300000.0); // Latest should be 300k
}

#[tokio::test]
async fn get_snapshot_history_for_token() {
    let app = spawn_app().await;
    let token = create_authenticated_client(&app).await;

    let mint_address = "So11111111111111111111111111111111111111112";
    let token_data = sample_token_data(mint_address, "SOL");
    
    let _ = app.api_client
        .post(&format!("{}/scout/discover", app.address))
        .header("Authorization", format!("Bearer {}", token))
        .json(&token_data)
        .send()
        .await
        .expect("Failed to create token");

    // Create 5 snapshots
    for i in 1..=5 {
        let snapshot_data = sample_market_snapshot(mint_address, (i * 100000) as f64, 500000.0);
        let _ = app.api_client
            .post(&format!("{}/scout/snapshot", app.address))
            .header("Authorization", format!("Bearer {}", token))
            .json(&snapshot_data)
            .send()
            .await
            .expect("Failed to create snapshot");
        
        tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;
    }

    // Get snapshot history
    let response = app.api_client
        .get(&format!("{}/scout/snapshot/{}/history?limit=10", app.address, mint_address))
        .header("Authorization", format!("Bearer {}", token))
        .send()
        .await
        .expect("Failed to execute request");

    assert_eq!(200, response.status().as_u16());

    let json_body: serde_json::Value = response.json().await.unwrap();
    let snapshots = json_body.as_array().unwrap();
    
    assert_eq!(snapshots.len(), 5);
}

#[tokio::test]
async fn update_market_snapshot_negative_values_rejected() {
    let app = spawn_app().await;
    let token = create_authenticated_client(&app).await;

    let mint_address = "So11111111111111111111111111111111111111112";
    let token_data = sample_token_data(mint_address, "SOL");
    
    let _ = app.api_client
        .post(&format!("{}/scout/discover", app.address))
        .header("Authorization", format!("Bearer {}", token))
        .json(&token_data)
        .send()
        .await
        .expect("Failed to create token");

    // Try to create snapshot with negative values
    let response = app.api_client
        .post(&format!("{}/scout/snapshot", app.address))
        .header("Authorization", format!("Bearer {}", token))
        .json(&json!({
            "mint_address": mint_address,
            "price_usd": -0.5,
            "volume_24h": -1000000.0,
            "liquidity": 500000.0,
            "price_change_24h": 5.2,
            "market_cap": 500000.0,
            "holder_count": 1500
        }))
        .send()
        .await
        .expect("Failed to execute request");

    assert_eq!(400, response.status().as_u16());
}

#[tokio::test]
async fn snapshot_with_zero_liquidity() {
    let app = spawn_app().await;
    let token = create_authenticated_client(&app).await;

    let mint_address = "So11111111111111111111111111111111111111112";
    let token_data = sample_token_data(mint_address, "SOL");
    
    let _ = app.api_client
        .post(&format!("{}/scout/discover", app.address))
        .header("Authorization", format!("Bearer {}", token))
        .json(&token_data)
        .send()
        .await
        .expect("Failed to create token");

    let snapshot_data = sample_market_snapshot(mint_address, 1000.0, 0.0);

    let response = app.api_client
        .post(&format!("{}/scout/snapshot", app.address))
        .header("Authorization", format!("Bearer {}", token))
        .json(&snapshot_data)
        .send()
        .await
        .expect("Failed to execute request");

    // Should succeed but be flagged as potentially dangerous
    assert_eq!(201, response.status().as_u16());

    let json_body: serde_json::Value = response.json().await.unwrap();
    assert_eq!(json_body["liquidity"], 0.0);
}
