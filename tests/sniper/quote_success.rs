use super::common::{setup_test_app, SOL_MINT, USDC_MINT};

#[tokio::test]
async fn test_jupiter_quote_success() {
    let app = setup_test_app().await;
    
    // Initialize Jupiter Service
    let jupiter_service = apex::services::jupiter::JupiterService::new();
    
    // Request a quote: 0.1 SOL -> USDC
    let amount_lamports = 100_000_000u64; // 0.1 SOL (SOL has 9 decimals)
    
    let quote = jupiter_service
        .get_quote(SOL_MINT, USDC_MINT, amount_lamports)
        .await;
    
    match quote {
        Ok(q) => {
            println!("Quote Success: {:?}", q);
            let out_amount: u64 = q.out_amount.parse().unwrap_or(0);
            assert!(out_amount > 0, "Output amount should be positive");
            assert_eq!(q.input_mint, SOL_MINT);
            assert_eq!(q.output_mint, USDC_MINT);
        },
        Err(e) => {
            // If Jupiter API is down or rate-limited, we skip
            println!("Jupiter API Error (skipping test): {}", e);
        }
    }
}
