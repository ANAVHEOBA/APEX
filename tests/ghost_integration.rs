use apex::modules::auditor::{crud as auditor_crud, model::AuditReport};
use rust_decimal::Decimal;
use std::str::FromStr;
use serde_json::Value;

mod common;
use common::{setup_test_app, TestApp};

#[tokio::test]
async fn test_ghost_proof_of_thought_api() {
    let app = setup_test_app().await;
    
    // 1. Setup: Insert a "BUY" decision into the DB (Simulating Alpha)
    let mint = "GhostMint123";
    
    // Must insert token first (FK constraint)
    sqlx::query!(
        "INSERT INTO token_candidates (mint_address, symbol, name, decimals) VALUES (?, 'GHOST', 'Ghost Token', 9)",
        mint
    )
    .execute(&app.db.pool)
    .await
    .expect("Failed to insert token");

    let report_id = auditor_crud::create_audit_report(
        &app.db.pool,
        mint,
        99,
        false, false, true, 
        Some(Decimal::from_str("5.0").unwrap())
    ).await.expect("Failed to create report");

    // Update with Alpha Decision
    auditor_crud::update_alpha_decision(
        &app.db.pool,
        report_id,
        "BUY",
        95,
        "The Ghost remembers seeing this pattern before. Strong community overlap with $PEPE."
    ).await.expect("Failed to update decision");

    // 2. Act: Call the Ghost API to get the Proof
    let client = reqwest::Client::new();
    let response = client
        .get(&format!("{}/ghost/proofs/{}", app.address, mint))
        .send()
        .await
        .expect("Failed to execute request");

    // 3. Assert: Verify the response
    assert_eq!(response.status().as_u16(), 200, "Ghost API should return 200 OK");
    
    let proof: Value = response.json().await.expect("Failed to parse JSON");
    
    println!("👻 Ghost Proof: {:?}", proof);

    // Check fields
    assert_eq!(proof["mint_address"], mint);
    assert_eq!(proof["decision"], "BUY");
    assert_eq!(proof["confidence"], 95);
    assert!(proof["reasoning"].as_str().unwrap().contains("The Ghost remembers"));
    
    // Check for "Proof Hash" (The cryptographic signature of the thought)
    assert!(proof["proof_hash"].is_string(), "Must contain a proof hash");
}
