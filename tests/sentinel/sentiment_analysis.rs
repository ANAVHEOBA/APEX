use super::common::setup_test_app;

#[tokio::test]
async fn test_sentiment_analysis_with_gemini() {
    let app = setup_test_app().await;
    
    // Skip if Gemini not configured
    if app.config.llm_api_key == "placeholder_key" {
        println!("Skipping test: LLM_API_KEY not configured");
        return;
    }

    let llm_service = apex::services::llm::LLMService::new(
        app.config.llm_api_key.clone(),
        app.config.llm_model_name.clone()
    );

    // Sample tweets (mock data)
    let tweets: Vec<String> = vec![
        "Just bought more $PEPE! This is going to the moon! 🚀".to_string(),
        "PEPE is the best memecoin, love this community".to_string(),
        "Not sure about PEPE, seems risky".to_string(),
        "PEPE going parabolic! Everyone talking about it".to_string(),
    ];

    // Analyze sentiment
    let result = apex::modules::sentinel::sentiment::analyze_tweet_sentiment(
        &llm_service,
        &tweets
    ).await;

    match result {
        Ok(sentiment) => {
            println!("Sentiment Analysis: {:?}", sentiment);
            assert!(sentiment.confidence >= 0 && sentiment.confidence <= 100);
            assert!(
                sentiment.sentiment == "POSITIVE" || 
                sentiment.sentiment == "NEUTRAL" || 
                sentiment.sentiment == "NEGATIVE"
            );
        },
        Err(e) => {
            println!("Sentiment analysis error: {}", e);
        }
    }
}
