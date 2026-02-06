use crate::common::spawn_app;
use ed25519_dalek::{Signer, SigningKey, VerifyingKey};
use rand::rngs::OsRng;
use serde_json::json;

#[tokio::test]
async fn login_failure_invalid_signature() {
    let app = spawn_app().await;

    let mut csprng = OsRng;
    let signing_key_a = SigningKey::generate(&mut csprng);
    let verifying_key_a = VerifyingKey::from(&signing_key_a);
    let pubkey_str_a = bs58::encode(verifying_key_a.to_bytes()).into_string();

    let signing_key_b = SigningKey::generate(&mut csprng);

    let challenge_response = app.api_client
        .post(&format!("{}/auth/challenge", app.address))
        .json(&json!({ "pubkey": pubkey_str_a }))
        .send()
        .await
        .unwrap();
    
    let challenge_message = challenge_response.json::<serde_json::Value>().await.unwrap()["message"]
        .as_str().unwrap().to_string();

    let signature = signing_key_b.sign(challenge_message.as_bytes());
    let signature_str = bs58::encode(signature.to_bytes()).into_string();

    let login_response = app.api_client
        .post(&format!("{}/auth/login", app.address))
        .json(&json!({
            "pubkey": pubkey_str_a,
            "signature": signature_str,
            "message": challenge_message
        }))
        .send()
        .await
        .unwrap();

    assert_eq!(401, login_response.status().as_u16());
}

#[tokio::test]
async fn login_failure_mismatched_message() {
    let app = spawn_app().await;
    let mut csprng = OsRng;
    let signing_key = SigningKey::generate(&mut csprng);
    let verifying_key = VerifyingKey::from(&signing_key);
    let pubkey_str = bs58::encode(verifying_key.to_bytes()).into_string();

    let signature = signing_key.sign(b"wrong message");
    let signature_str = bs58::encode(signature.to_bytes()).into_string();

    let login_response = app.api_client
        .post(&format!("{}/auth/login", app.address))
        .json(&json!({
            "pubkey": pubkey_str,
            "signature": signature_str,
            "message": "correct message" 
        }))
        .send()
        .await
        .unwrap();

    assert_eq!(401, login_response.status().as_u16());
}