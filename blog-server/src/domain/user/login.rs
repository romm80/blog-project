use crate::domain::user::{Password, Username};

pub struct Login {
    pub username: Username,
    pub password: Password,
}

impl Login {
    pub fn new(username: &str, password: &str) -> Self {
        Self {
            username: Username::new_unchecked(username.to_string()),
            password: Password::new_unchecked(password.to_string()),
        }
    }
}
