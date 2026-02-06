use crate::{application::ports, domain::error::DomainError, infrastructure::config::AppConfig};
use argon2::{
    password_hash::{rand_core::OsRng, SaltString}, Argon2, PasswordHash, PasswordHasher,
    PasswordVerifier,
};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use sqlx::types::chrono::Utc;
use std::time::Duration;
use tracing::error;

#[derive(Clone)]
pub struct Argon2Hasher;

impl Argon2Hasher {
    pub fn new() -> Self {
        Self {}
    }
}

impl ports::PasswordHasher for Argon2Hasher {
    fn hash_password(&self, password: String) -> Result<String, DomainError> {
        let salt = SaltString::generate(&mut OsRng);
        Argon2::default()
            .hash_password(password.as_bytes(), &salt)
            .map(|hash| hash.to_string())
            .map_err(|e| {
                error!("argon2 hash error: {}", e);
                DomainError::Internal(e.to_string())
            })
    }

    fn verify_password(&self, password: &str, hash: &str) -> Result<(), DomainError> {
        let parsed_hash =
            PasswordHash::new(hash).map_err(|e| DomainError::Internal(e.to_string()))?;
        let argon2 = Argon2::default();
        argon2
            .verify_password(password.as_bytes(), &parsed_hash)
            .map_err(|_| DomainError::Authentication("wrong password".to_string()))?;
        Ok(())
    }
}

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
