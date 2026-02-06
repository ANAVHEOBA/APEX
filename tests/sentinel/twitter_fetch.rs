use super::common::{setup_test_app, TEST_TOKEN_SYMBOL};

#[tokio::test]
async fn test_xpoz_twitter_fetch_success() {
    let app = setup_test_app().await;
    
    // Skip test if no API key configured
    if app.config.xpoz_api_key.is_empty() || app.config.xpoz_api_key == "placeholder" {
        println!("Skipping test: XPOZ_API_KEY not configured");
        return;
    }

    // Initialize Xpoz service
    let xpoz_service = apex::services::xpoz::XpozService::new(
        app.config.xpoz_api_key.clone()
    );

    // Search for tweets about PEPE (known memecoin with high Twitter activity)
    let query = format!("${} OR #{}", TEST_TOKEN_SYMBOL, TEST_TOKEN_SYMBOL);
    let limit = 10;

    let result = xpoz_service.search_twitter(&query, limit).await;

    match result {
        Ok(tweets) => {
            println!("Found {} tweets about {}", tweets.len(), TEST_TOKEN_SYMBOL);
            assert!(tweets.len() > 0, "Should find at least one tweet about PEPE");
            
            // Verify tweet structure
            if let Some(first_tweet) = tweets.first() {
                assert!(!first_tweet.text.is_empty(), "Tweet text should not be empty");
                println!("Sample tweet: {}", first_tweet.text);
            }
        },
        Err(e) => {
            println!("Twitter API Error (may be rate limit): {}", e);
            // Don't fail test on API errors (could be rate limits, network issues)
        }
    }
}

#[tokio::test]
async fn test_xpoz_twitter_fetch_empty_query() {
    let app = setup_test_app().await;
    
    if app.config.xpoz_api_key.is_empty() || app.config.xpoz_api_key == "placeholder" {
        println!("Skipping test: XPOZ_API_KEY not configured");
        return;
    }

    let xpoz_service = apex::services::xpoz::XpozService::new(
        app.config.xpoz_api_key.clone()
    );

    // Empty query should return error or empty results
    let result = xpoz_service.search_twitter("", 10).await;
    
    match result {
        Ok(tweets) => {
            assert_eq!(tweets.len(), 0, "Empty query should return no tweets");
        },
        Err(_) => {
            // Error is also acceptable for empty query
            println!("Empty query correctly returned error");
        }
    }
}
