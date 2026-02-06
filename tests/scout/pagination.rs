use crate::common::{spawn_app, create_authenticated_client, sample_token_data};

#[tokio::test]
async fn paginate_tokens_first_page() {
    let app = spawn_app().await;
    let token = create_authenticated_client(&app).await;

    // Create 15 tokens
    for i in 1..=15 {
        let mint = format!("Token{}11111111111111111111111111111111111", i);
        let symbol = format!("TKN{}", i);
        let token_data = sample_token_data(&mint, &symbol);
        
        let _ = app.api_client
            .post(&format!("{}/scout/discover", app.address))
            .header("Authorization", format!("Bearer {}", token))
            .json(&token_data)
            .send()
            .await
            .expect("Failed to create token");
    }

    // Get first page (limit=10)
    let response = app.api_client
        .get(&format!("{}/scout/tokens?page=1&limit=10", app.address))
        .header("Authorization", format!("Bearer {}", token))
        .send()
        .await
        .expect("Failed to execute request");

    assert_eq!(200, response.status().as_u16());

    let json_body: serde_json::Value = response.json().await.unwrap();
    let tokens = json_body["data"].as_array().unwrap();
    
    assert_eq!(tokens.len(), 10);
    assert_eq!(json_body["pagination"]["total"], 15);
    assert_eq!(json_body["pagination"]["page"], 1);
    assert_eq!(json_body["pagination"]["limit"], 10);
    assert_eq!(json_body["pagination"]["total_pages"], 2);
}

#[tokio::test]
async fn paginate_tokens_second_page() {
    let app = spawn_app().await;
    let token = create_authenticated_client(&app).await;

    // Create 15 tokens
    for i in 1..=15 {
        let mint = format!("Token{}11111111111111111111111111111111111", i);
        let symbol = format!("TKN{}", i);
        let token_data = sample_token_data(&mint, &symbol);
        
        let _ = app.api_client
            .post(&format!("{}/scout/discover", app.address))
            .header("Authorization", format!("Bearer {}", token))
            .json(&token_data)
            .send()
            .await
            .expect("Failed to create token");
    }

    // Get second page
    let response = app.api_client
        .get(&format!("{}/scout/tokens?page=2&limit=10", app.address))
        .header("Authorization", format!("Bearer {}", token))
        .send()
        .await
        .expect("Failed to execute request");

    assert_eq!(200, response.status().as_u16());

    let json_body: serde_json::Value = response.json().await.unwrap();
    let tokens = json_body["data"].as_array().unwrap();
    
    assert_eq!(tokens.len(), 5); // Only 5 tokens on second page
    assert_eq!(json_body["pagination"]["page"], 2);
}

#[tokio::test]
async fn paginate_with_custom_limit() {
    let app = spawn_app().await;
    let token = create_authenticated_client(&app).await;

    // Create 10 tokens
    for i in 1..=10 {
        let mint = format!("Token{}11111111111111111111111111111111111", i);
        let symbol = format!("TKN{}", i);
        let token_data = sample_token_data(&mint, &symbol);
        
        let _ = app.api_client
            .post(&format!("{}/scout/discover", app.address))
            .header("Authorization", format!("Bearer {}", token))
            .json(&token_data)
            .send()
            .await
            .expect("Failed to create token");
    }

    // Get with limit=5
    let response = app.api_client
        .get(&format!("{}/scout/tokens?page=1&limit=5", app.address))
        .header("Authorization", format!("Bearer {}", token))
        .send()
        .await
        .expect("Failed to execute request");

    assert_eq!(200, response.status().as_u16());

    let json_body: serde_json::Value = response.json().await.unwrap();
    let tokens = json_body["data"].as_array().unwrap();
    
    assert_eq!(tokens.len(), 5);
    assert_eq!(json_body["pagination"]["total_pages"], 2);
}

#[tokio::test]
async fn pagination_invalid_page_number() {
    let app = spawn_app().await;
    let token = create_authenticated_client(&app).await;

    let response = app.api_client
        .get(&format!("{}/scout/tokens?page=0&limit=10", app.address))
        .header("Authorization", format!("Bearer {}", token))
        .send()
        .await
        .expect("Failed to execute request");

    assert_eq!(400, response.status().as_u16());
}

#[tokio::test]
async fn pagination_limit_too_large() {
    let app = spawn_app().await;
    let token = create_authenticated_client(&app).await;

    // Try to get 1000 items (exceeds max limit of 100)
    let response = app.api_client
        .get(&format!("{}/scout/tokens?page=1&limit=1000", app.address))
        .header("Authorization", format!("Bearer {}", token))
        .send()
        .await
        .expect("Failed to execute request");

    assert_eq!(400, response.status().as_u16());

    let json_body: serde_json::Value = response.json().await.unwrap();
    assert!(json_body["error"].as_str().unwrap().contains("limit"));
}

#[tokio::test]
async fn pagination_beyond_available_pages() {
    let app = spawn_app().await;
    let token = create_authenticated_client(&app).await;

    // Create only 5 tokens
    for i in 1..=5 {
        let mint = format!("Token{}11111111111111111111111111111111111", i);
        let symbol = format!("TKN{}", i);
        let token_data = sample_token_data(&mint, &symbol);
        
        let _ = app.api_client
            .post(&format!("{}/scout/discover", app.address))
            .header("Authorization", format!("Bearer {}", token))
            .json(&token_data)
            .send()
            .await
            .expect("Failed to create token");
    }

    // Try to get page 10
    let response = app.api_client
        .get(&format!("{}/scout/tokens?page=10&limit=10", app.address))
        .header("Authorization", format!("Bearer {}", token))
        .send()
        .await
        .expect("Failed to execute request");

    assert_eq!(200, response.status().as_u16());

    let json_body: serde_json::Value = response.json().await.unwrap();
    let tokens = json_body["data"].as_array().unwrap();
    
    assert_eq!(tokens.len(), 0); // Empty array for pages beyond available
}

#[tokio::test]
async fn default_pagination_values() {
    let app = spawn_app().await;
    let token = create_authenticated_client(&app).await;

    // Create 5 tokens
    for i in 1..=5 {
        let mint = format!("Token{}11111111111111111111111111111111111", i);
        let symbol = format!("TKN{}", i);
        let token_data = sample_token_data(&mint, &symbol);
        
        let _ = app.api_client
            .post(&format!("{}/scout/discover", app.address))
            .header("Authorization", format!("Bearer {}", token))
            .json(&token_data)
            .send()
            .await
            .expect("Failed to create token");
    }

    // Get without specifying page or limit
    let response = app.api_client
        .get(&format!("{}/scout/tokens", app.address))
        .header("Authorization", format!("Bearer {}", token))
        .send()
        .await
        .expect("Failed to execute request");

    assert_eq!(200, response.status().as_u16());

    let json_body: serde_json::Value = response.json().await.unwrap();
    
    // Should default to page=1, limit=50
    assert_eq!(json_body["pagination"]["page"], 1);
    assert_eq!(json_body["pagination"]["limit"], 50);
}
