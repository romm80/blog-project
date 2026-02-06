use crate::{application::ports, domain::error::DomainError};
use argon2::{
    password_hash::{rand_core::OsRng, SaltString}, Argon2, PasswordHash, PasswordHasher,
    PasswordVerifier,
};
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
