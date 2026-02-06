use serde::{Deserialize, Serialize};
use axum::{
    extract::{FromRequestParts, FromRef},
    http::request::Parts,
};
use std::sync::Arc;
use crate::app::AppState;
use crate::services::error::AppError;
use crate::services::jwt::decode_jwt;

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String, 
    pub exp: usize,
    pub role: String,
}

impl<S> FromRequestParts<S> for Claims 
where
    Arc<AppState>: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let state = Arc::<AppState>::from_ref(state);
        
        let auth_header = parts.headers.get("Authorization")
            .and_then(|h| h.to_str().ok())
            .ok_or(AppError::Unauthorized)?;

        if !auth_header.starts_with("Bearer ") {
            return Err(AppError::Unauthorized);
        }

        let token = &auth_header[7..];
        decode_jwt(token, &state.config.jwt_secret)
    }
}
