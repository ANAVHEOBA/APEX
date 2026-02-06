use crate::common::spawn_app;
use ed25519_dalek::{Signer, SigningKey, VerifyingKey};
use rand::rngs::OsRng;
use serde_json::json;

#[tokio::test]
async fn registration_success_new_user() {
    let app = spawn_app().await;

    let mut csprng = OsRng;
    let signing_key = SigningKey::generate(&mut csprng);
    let verifying_key = VerifyingKey::from(&signing_key);
    let pubkey_str = bs58::encode(verifying_key.to_bytes()).into_string();

    let challenge_response = app.api_client
        .post(&format!("{}/auth/challenge", app.address))
        .json(&json!({ "pubkey": pubkey_str }))
        .send()
        .await
        .expect("Failed to execute request");

    let challenge_json: serde_json::Value = challenge_response.json().await.expect("Failed to parse JSON");
    let challenge_message = challenge_json["message"].as_str().expect("Message field missing");

    let signature = signing_key.sign(challenge_message.as_bytes());
    let signature_str = bs58::encode(signature.to_bytes()).into_string();

    let login_response = app.api_client
        .post(&format!("{}/auth/login", app.address))
        .json(&json!({
            "pubkey": pubkey_str,
            "signature": signature_str,
            "message": challenge_message 
        }))
        .send()
        .await
        .expect("Failed to execute login request");

    assert_eq!(200, login_response.status().as_u16());

    let saved_user = sqlx::query("SELECT pubkey FROM users WHERE pubkey = ?")
        .bind(pubkey_str)
        .fetch_optional(&app.db_pool)
        .await
        .expect("Failed to fetch user");

    assert!(saved_user.is_some());
}