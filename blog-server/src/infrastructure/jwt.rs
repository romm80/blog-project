use crate::{application::ports, domain::error::DomainError, infrastructure::config::AppConfig};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use sqlx::types::chrono::Utc;
use std::time::Duration;
use tracing::error;

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: i64,
    pub username: String,
    iat: i64,
    exp: i64,
}

#[derive(Clone)]
pub struct JwtService {
    secret: String,
    exp: u64,
}

impl JwtService {
    pub fn new(cfg: &AppConfig) -> Self {
        Self {
            secret: cfg.jwt_secret.clone(),
            exp: cfg.jwt_expiration_hours,
        }
    }

    pub fn verify(&self, token: &str) -> Result<i64, DomainError> {
        let token_data = decode::<Claims>(
            token,
            &DecodingKey::from_secret(self.secret.as_ref()),
            &Validation::default(),
        )
        .map_err(|_| DomainError::Authentication("invalid token".to_string()))?;

        Ok(token_data.claims.sub)
    }
}

impl ports::TokenService for JwtService {
    fn generate(&self, user_id: i64, username: String) -> Result<String, DomainError> {
        let now = Utc::now();
        let claims = Claims {
            sub: user_id,
            username,
            iat: now.timestamp(),
            exp: (now + Duration::from_hours(self.exp)).timestamp(),
        };

        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(self.secret.as_ref()),
        )
        .map_err(|e| {
            error!("jwt encode error: {}", e);
            DomainError::Internal(e.to_string())
        })
    }
}
