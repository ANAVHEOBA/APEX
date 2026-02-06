use super::common::setup_test_app;

#[tokio::test]
async fn test_jupiter_quote_invalid_mint() {
    let _app = setup_test_app().await;
    
    let jupiter_service = apex::services::jupiter::JupiterService::new();
    
    // Invalid mint address
    let result = jupiter_service
        .get_quote("InvalidMintAddress", "AlsoInvalid", 1000)
        .await;
    
    assert!(result.is_err(), "Should fail with invalid mint addresses");
}

#[tokio::test]
async fn test_jupiter_quote_zero_amount() {
    let _app = setup_test_app().await;
    
    let jupiter_service = apex::services::jupiter::JupiterService::new();
    
    let sol = "So11111111111111111111111111111111111111112";
    let usdc = "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v";
    
    let result = jupiter_service
        .get_quote(sol, usdc, 0)
        .await;
    
    // Jupiter might reject 0 or might return it; we just test it doesn't panic
    println!("Zero amount result: {:?}", result);
}
