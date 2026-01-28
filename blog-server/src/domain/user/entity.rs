use crate::domain::user::NewUser;
use crate::domain::{
    ids::UserId,
    user::{email::Email, username::Username},
};
use chrono::{DateTime, Utc};

pub struct User {
    pub id: UserId,
    pub username: Username,
    pub email: Email,
    pub password_hash: String,
    pub created_at: DateTime<Utc>,
}

impl User {
    pub fn new_user(new_user: NewUser, password_hash: String) -> Self {
        Self {
            id: UserId::default(),
            username: new_user.username,
            email: new_user.email,
            password_hash,
            created_at: DateTime::default(),
        }
    }
}
