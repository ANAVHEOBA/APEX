use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use crate::middleware::auth::Claims;
use crate::services::error::{AppError, AppResult};

pub fn create_jwt(claims: &Claims, secret: &str) -> AppResult<String> {
    encode(
        &Header::default(),
        claims,
        &EncodingKey::from_secret(secret.as_ref()),
    )
    .map_err(|_| AppError::AuthError("Token generation failed".to_string()))
}

pub fn decode_jwt(token: &str, secret: &str) -> AppResult<Claims> {
    let token_data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_ref()),
        &Validation::default(),
    )
    .map_err(|_| AppError::Unauthorized)?;

    Ok(token_data.claims)
}
