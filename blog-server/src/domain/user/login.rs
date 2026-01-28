use crate::domain::error::DomainError;
use crate::domain::user::{Password, Username};

pub struct Login {
    pub username: Username,
    pub password: Password,
}

impl Login {
    pub fn new(username: &str, password: &str) -> Result<Self, DomainError> {
        Ok(Self {
            username: Username::new(username)?,
            password: Password::new(password)?,
        })
    }
}
