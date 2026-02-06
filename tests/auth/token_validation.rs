use crate::common::spawn_app;
use ed25519_dalek::{Signer, SigningKey, VerifyingKey};
use rand::rngs::OsRng;
use serde_json::json;

#[tokio::test]
async fn access_protected_route_with_valid_token() {
    let app = spawn_app().await;

    let mut csprng = OsRng;
    let signing_key = SigningKey::generate(&mut csprng);
    let verifying_key = VerifyingKey::from(&signing_key);
    let pubkey_str = bs58::encode(verifying_key.to_bytes()).into_string();

    let challenge_resp = app.api_client
        .post(&format!("{}/auth/challenge", app.address))
        .json(&json!({ "pubkey": pubkey_str }))
        .send()
        .await.unwrap();
    let msg = challenge_resp.json::<serde_json::Value>().await.unwrap()["message"].as_str().unwrap().to_string();

    let sig = signing_key.sign(msg.as_bytes());
    let sig_str = bs58::encode(sig.to_bytes()).into_string();

    let login_resp = app.api_client
        .post(&format!("{}/auth/login", app.address))
        .json(&json!({ "pubkey": pubkey_str, "signature": sig_str, "message": msg }))
        .send()
        .await.unwrap();
    let token = login_resp.json::<serde_json::Value>().await.unwrap()["token"].as_str().unwrap().to_string();

    let response = app.api_client
        .get(&format!("{}/auth/me", app.address))
        .header("Authorization", format!("Bearer {}", token))
        .send()
        .await
        .expect("Failed to call protected route");

    assert_eq!(200, response.status().as_u16());
}

#[tokio::test]
async fn access_protected_route_fails_without_token() {
    let app = spawn_app().await;

    let response = app.api_client
        .get(&format!("{}/auth/me", app.address))
        .send()
        .await
        .expect("Failed to call protected route");

    assert_eq!(401, response.status().as_u16());
}