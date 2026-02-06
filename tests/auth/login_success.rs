use crate::common::spawn_app;
use ed25519_dalek::{Signer, SigningKey, VerifyingKey};
use rand::rngs::OsRng;
use serde_json::json;

#[tokio::test]
async fn login_success_existing_user() {
    let app = spawn_app().await;

    let mut csprng = OsRng;
    let signing_key = SigningKey::generate(&mut csprng);
    let verifying_key = VerifyingKey::from(&signing_key);
    let pubkey_str = bs58::encode(verifying_key.to_bytes()).into_string();

    sqlx::query("INSERT INTO users (pubkey) VALUES (?)")
        .bind(&pubkey_str)
        .execute(&app.db_pool)
        .await
        .expect("Failed to insert existing user");

    let challenge_response = app.api_client
        .post(&format!("{}/auth/challenge", app.address))
        .json(&json!({ "pubkey": pubkey_str }))
        .send()
        .await
        .expect("Failed to execute request");
    
    let challenge_message = challenge_response.json::<serde_json::Value>().await.unwrap()["message"]
        .as_str().unwrap().to_string();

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
    
    let json_body: serde_json::Value = login_response.json().await.unwrap();
    assert!(json_body.get("token").is_some());
}