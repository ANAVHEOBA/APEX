use axum::{extract::State, Json, response::IntoResponse};
use std::sync::Arc;
use crate::app::AppState;
use crate::modules::auth::model::{ChallengeRequest, ChallengeResponse, LoginRequest, LoginResponse};
use crate::middleware::auth::Claims;
use crate::modules::auth::crud;
use crate::services::error::{AppResult, AppError};
use crate::services::jwt::create_jwt;
use chrono::{Utc, Duration};
use ed25519_dalek::{VerifyingKey, Signature, Verifier};
use std::convert::TryInto;

pub async fn get_challenge(
    Json(_payload): Json<ChallengeRequest>
) -> impl IntoResponse {
    let nonce = format!("Sign this message to login to APEX: {}", Utc::now().timestamp());
    Json(ChallengeResponse { message: nonce })
}

pub async fn login(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<LoginRequest>
) -> AppResult<Json<LoginResponse>> {
    // 1. Verify Solana Signature
    let pubkey_bytes = bs58::decode(&payload.pubkey).into_vec()
        .map_err(|_| AppError::InvalidInput("Invalid pubkey format".into()))?;
    
    let sig_bytes = bs58::decode(&payload.signature).into_vec()
        .map_err(|_| AppError::InvalidInput("Invalid signature format".into()))?;

    let verifying_key_bytes: [u8; 32] = pubkey_bytes.try_into()
        .map_err(|_| AppError::InvalidInput("Invalid pubkey length".into()))?;
    
    let verifying_key = VerifyingKey::from_bytes(&verifying_key_bytes)
        .map_err(|_| AppError::InvalidInput("Invalid verifying key".into()))?;
    
    let signature_bytes: [u8; 64] = sig_bytes.try_into()
        .map_err(|_| AppError::InvalidInput("Invalid signature length".into()))?;
    
    let signature = Signature::from_bytes(&signature_bytes);

    verifying_key.verify(payload.message.as_bytes(), &signature)
        .map_err(|_| AppError::AuthError("Invalid signature".into()))?;

    // 2. Check or Create User
    let user = crud::find_user_by_pubkey(&state.db.pool, &payload.pubkey).await?;

    let role = match user {
        Some(u) => {
            let _ = crud::update_last_login(&state.db.pool, &payload.pubkey).await;
            u.role
        },
        None => {
            crud::create_user(&state.db.pool, &payload.pubkey).await?;
            "user".to_string()
        }
    };

    // 3. Generate JWT
    let expiration = Utc::now()
        .checked_add_signed(Duration::hours(24))
        .expect("valid timestamp")
        .timestamp() as usize;

    let claims = Claims {
        sub: payload.pubkey,
        exp: expiration,
        role,
    };

    let token = create_jwt(&claims, &state.config.jwt_secret)?;

    Ok(Json(LoginResponse { token }))
}

pub async fn get_me(
    State(state): State<Arc<AppState>>,
    claims: Claims,
) -> AppResult<impl IntoResponse> {
    let user = crud::find_user_by_pubkey(&state.db.pool, &claims.sub).await?
        .ok_or(AppError::NotFound("User not found".into()))?;

    Ok(Json(user))
}