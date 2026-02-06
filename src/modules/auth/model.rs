use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use chrono::{DateTime, Utc};

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct User {
    pub id: Option<u64>, 
    pub pubkey: String,
    pub created_at: DateTime<Utc>,
    pub last_login: Option<DateTime<Utc>>,
    pub role: String, 
}

#[derive(Debug, Deserialize)]
pub struct ChallengeRequest {
    #[allow(dead_code)]
    pub pubkey: String,
}

#[derive(Debug, Serialize)]
pub struct ChallengeResponse {
    pub message: String,
}

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub pubkey: String,
    pub signature: String, 
    pub message: String,
}

#[derive(Debug, Serialize)]
pub struct LoginResponse {
    pub token: String,
}

