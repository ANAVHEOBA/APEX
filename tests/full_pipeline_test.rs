use apex::config::environment::Config;
use apex::config::db::Database;
use apex::modules::auditor::{crud as auditor_crud, model::AuditReport};
use apex::services::llm::LLMService;
use rust_decimal::Decimal;
use std::str::FromStr;

mod common;
use common::{setup_test_app, TestApp};

#[tokio::test]
async fn test_full_autonomous_pipeline_flow() {
    let app = setup_test_app().await;
    
    // Skip if keys not configured (Mocking would be better, but we want integration)
    // For local dev, maybe we want to run it even if keys aren't set? 
    // But analyze_token hits real LLM API. 
    // Let's assume user has keys set in .env or skip.
    if app.config.llm_api_key.contains("placeholder") {
        println!("Skipping full pipeline test: LLM_API_KEY not configured");
        return;
    }

    println!("🚀 Starting Full Pipeline Integration Test...");

    // 1. SCOUT: Simulate finding a new token
    let mint_address = "TestMintAddress123456789";
    let token_symbol = "$HIVE";
    let token_name = "The Hive Mind";
    
    println!("Step 1 [Scout]: Found token {} ({})", token_name, token_symbol);
    sqlx::query!(
        "INSERT INTO token_candidates (mint_address, symbol, name, decimals, supply, verified, discovered_at) 
         VALUES (?, ?, ?, 9, '1000000000', true, NOW())",
        mint_address, token_symbol, token_name
    )
    .execute(&app.db.pool)
    .await
    .expect("Failed to insert token candidate");

    // 2. AUDITOR: Simulate passing a safety check (RugCheck)
    println!("Step 2 [Auditor]: Running safety checks...");
    let report_id = auditor_crud::create_audit_report(
        &app.db.pool,
        mint_address,
        90, // High Safety Score
        false, // Mintable
        false, // Freezable
        true,  // LP Locked
        Some(Decimal::from_str("10.5").unwrap()) // Top Holders
    )
    .await
    .expect("Failed to create audit report");
    println!("   -> Audit PASSED (Score: 90/100)");

    // 3. SENTINEL: Simulate positive social sentiment (Xpoz/Gemini)
    println!("Step 3 [Sentinel]: Analyzing social signals...");
    sqlx::query!(
        "INSERT INTO social_signals (token_address, sentiment_score, sentiment_confidence, sentiment_reasoning, tweet_count, created_at)
         VALUES (?, 'POSITIVE', 95, 'Everyone is talking about the Hive Mind. Strong community vibes.', 100, NOW())",
        token_symbol
    )
    .execute(&app.db.pool)
    .await
    .expect("Failed to insert social signal");
    println!("   -> Sentiment POSITIVE (Conf: 95%)");

    // 4. ALPHA: Run the Decision Engine
    println!("Step 4 [Alpha]: Making trading decision...");
    
    // Simulate Alpha Worker Logic
    // Fetch pending audit
    let pending_reports = auditor_crud::get_pending_alpha_audits(&app.db.pool, 1)
        .await
        .expect("Failed to fetch pending audits");
    
    assert!(!pending_reports.is_empty(), "Alpha should see the pending audit");
    let report = &pending_reports[0];
    assert_eq!(report.id, report_id, "Should match our inserted report");

    // Fetch Token Data
    let token_data = sqlx::query!(
        "SELECT symbol, name FROM token_candidates WHERE mint_address = ?",
        report.mint_address
    )
    .fetch_one(&app.db.pool)
    .await
    .unwrap();

    // Fetch Social Data
    let social_data = sqlx::query!(
        "SELECT sentiment_score, tweet_count FROM social_signals WHERE token_address = ?",
        token_data.symbol
    )
    .fetch_one(&app.db.pool)
    .await
    .unwrap();

    // Init LLM (Using real service to verify prompt logic)
    let llm_service = LLMService::new(
        app.config.llm_api_key.clone(),
        app.config.llm_model_name.clone()
    );

    // Analyze using the NEW signature (integrating Sentinel data)
    let analysis = llm_service.analyze_token(
        &token_data.symbol, 
        &token_data.name, 
        report.risk_score,
        Some(social_data.sentiment_score),
        Some(social_data.tweet_count.unwrap_or(0))
    )
    .await
    .expect("LLM Analysis failed");

    println!("   -> Alpha Output: {:?}", analysis);
    
    // Logic Verification: POSITIVE + Safe (90) should be BUY
    assert_eq!(analysis.decision, "BUY", "Alpha should decide BUY for safe + positive token");

    // Persist Decision
    auditor_crud::update_alpha_decision(
        &app.db.pool, 
        report.id, 
        &analysis.decision, 
        analysis.confidence, 
        &analysis.reasoning
    )
    .await
    .expect("Failed to save decision");

    // 5. SNIPER: Verify Execution Trigger
    println!("Step 5 [Sniper]: Checking for execution trigger...");
    
    // Sniper polls get_confirmed_buys
    let confirmed_buys = auditor_crud::get_confirmed_buys(&app.db.pool, 10)
        .await
        .expect("Failed to fetch confirmed buys");
    
    let buy_order = confirmed_buys.iter().find(|r| r.mint_address == mint_address);
    assert!(buy_order.is_some(), "Sniper should see the CONFIRMED BUY order");
    
    println!("✅ FULL PIPELINE SYNCED: Scout -> Auditor -> Sentinel -> Alpha -> Sniper (Ready)");
}
