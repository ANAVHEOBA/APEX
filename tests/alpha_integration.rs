use apex::modules::auditor::crud;
use apex::modules::scout::crud as scout_crud;
use apex::config::db::Database;
use apex::config::environment::Config;
use rust_decimal::Decimal;
use rust_decimal::prelude::FromPrimitive;
use std::sync::Arc;
use apex::app;
use apex::services::llm::LLMService;

#[tokio::test]
async fn test_alpha_pending_fetch() {
    // 1. Setup
    let config = Config::from_env();
    let db = Database::connect(&config.database_url).await.expect("Failed to connect to DB");
    
    // 2. Clear previous data
    let _ = sqlx::query!("DELETE FROM audit_reports").execute(&db.pool).await;
    let _ = sqlx::query!("DELETE FROM token_candidates").execute(&db.pool).await;

    // 3. Insert Token
    let mint = "AlphaTestMint123";
    scout_crud::create_token_candidate(
        &db.pool,
        mint,
        "TEST",
        "Test Token",
        9,
        None,
        false
    ).await.expect("Failed to create token");

    // 4. Insert Audit Report (Passed Safety Check > 50)
    crud::create_audit_report(
        &db.pool,
        mint,
        85, // Score > 50
        false,
        false,
        false,
        None
    ).await.expect("Failed to create audit report");

    // 5. Verify it is "Pending Alpha"
    let pending = crud::get_pending_alpha_audits(&db.pool, 10).await.expect("Failed to fetch pending");
    
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0].mint_address, mint);
    assert_eq!(pending[0].alpha_decision, None);
}

#[tokio::test]
async fn test_real_llm_call_gemini() {
    // 1. Setup Service
    // This uses the .env file credentials we just set
    let config = Config::from_env();
    
    if config.llm_api_key == "placeholder_key" {
        println!("Skipping real LLM test: No API Key");
        return;
    }

    let service = LLMService::new(config.llm_api_key.clone(), config.llm_model_name.clone());

    println!("Testing LLM Service with model: {}", config.llm_model_name);

    // 2. Call Analyze
    // "Pepe" is a known narrative, should trigger BUY or high confidence.
    let result = service.analyze_token("PEPE", "Pepe The Frog", 85).await;
    
    match result {
        Ok(analysis) => {
            println!("LLM Analysis Success: {:?}", analysis);
            assert!(analysis.confidence >= 0 && analysis.confidence <= 100);
            assert!(analysis.decision == "BUY" || analysis.decision == "PASS");
            assert!(!analysis.reasoning.is_empty());
        },
        Err(e) => {
            panic!("LLM Call Failed: {}", e);
        }
    }
}
