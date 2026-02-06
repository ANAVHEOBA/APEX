use crate::common_utils::spawn_app;
use serde_json::json;

#[tokio::test]
async fn audit_token_invalid_mint_length() {
    let app = spawn_app().await;

    let response = app.api_client
        .post(&format!("{}/auditor/audit", app.address))
        .json(&json!({
            "mint_address": "short"
        }))
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(400, response.status().as_u16());
}

#[tokio::test]
async fn audit_token_missing_field() {
    let app = spawn_app().await;

    // Sending empty body/missing mint_address
    let response = app.api_client
        .post(&format!("{}/auditor/audit", app.address))
        .json(&json!({}))
        .send()
        .await
        .expect("Failed to send request");

    // Expect 400 or 422 depending on how validator handles missing required deserialization field
    // Json extract usually returns 422 for missing fields, Validation returns 400.
    let status = response.status().as_u16();
    assert!(status == 400 || status == 422, "Got status: {}", status);
}
