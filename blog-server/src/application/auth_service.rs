use crate::application::ports;
use crate::domain::error::DomainError;
use crate::domain::user::{Login, NewUser, User};
use tokio::task;
use tracing::info;

#[derive(Clone)]
pub struct AuthService<H, R, T>
where
    H: ports::PasswordHasher,
    R: ports::UserRepository,
    T: ports::TokenService,
{
    password_hasher: H,
    user_repo: R,
    token_service: T,
}

impl<H, R, T> AuthService<H, R, T>
where
    H: ports::PasswordHasher,
    R: ports::UserRepository,
    T: ports::TokenService,
{
    pub fn new(password_hasher: H, user_repo: R, token_service: T) -> Self {
        Self {
            password_hasher,
            user_repo,
            token_service,
        }
    }

    pub async fn register(&self, new_user: NewUser) -> Result<(String, User), DomainError> {
        let hasher = self.password_hasher.clone();
        let password = new_user.password.as_str().to_owned();
        let hash = task::spawn_blocking(move || hasher.hash_password(password))
            .await
            .map_err(|e| DomainError::Internal(e.to_string()))??;

        let username = new_user.username.as_str().to_string();
        let user = self
            .user_repo
            .create(User::new_user(new_user, hash))
            .await?;
        info!(user_id = ?user.id, username = ?user.username, email = ?user.email, "created new user");

        let token = self.token_service.generate(user.id.0, username)?;
        Ok((token, user))
    }

    pub async fn login(&self, login: Login) -> Result<(String, User), DomainError> {
        match self
            .user_repo
            .find_by_username(login.username.as_str())
            .await?
        {
            None => Err(DomainError::Authentication(
                "user not found or wrong password".to_string(),
            )),
            Some(user) => {
                let id = &user.id;
                match self
                    .password_hasher
                    .verify_password(login.password.as_str(), &user.password_hash)
                {
                    Ok(_) => {
                        let token = self
                            .token_service
                            .generate(id.0, login.username.as_str().to_string())?;
                        Ok((token, user))
                    }
                    Err(_) => Err(DomainError::Authentication(
                        "user not found or wrong password".to_string(),
                    )),
                }
            }
        }
    }
}
