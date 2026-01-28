use crate::domain::error::DomainError;
use crate::domain::user::{Email, Password, Username};

pub struct NewUser {
    pub username: Username,
    pub email: Email,
    pub password: Password,
}

impl NewUser {
    pub fn new(username: &str, email: &str, password: &str) -> Result<Self, DomainError> {
        Ok(Self {
            username: Username::new(username)?,
            email: Email::new(email)?,
            password: Password::new(password)?,
        })
    }
}
