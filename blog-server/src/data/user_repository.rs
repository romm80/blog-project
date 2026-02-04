use crate::application::ports::UserRepository;
use crate::data::map_db_error;
use crate::domain::{
    error::DomainError,
    user::User,
    user::{Email, Username},
};
use sqlx::{
    types::chrono::{DateTime, Utc}, FromRow,
    PgPool,
};
use tracing::error;

#[derive(FromRow)]
struct UserRow {
    id: i64,
    username: String,
    email: String,
    password_hash: String,
    created_at: DateTime<Utc>,
}

impl TryFrom<UserRow> for User {
    type Error = DomainError;
    fn try_from(user: UserRow) -> Result<Self, Self::Error> {
        Ok(User {
            id: user.id.into(),
            username: Username::new(&user.username)?,
            email: Email::new(&user.email)?,
            password_hash: user.password_hash,
            created_at: user.created_at,
        })
    }
}

#[derive(Clone)]
pub struct PostgresUserRepository {
    pool: PgPool,
}

impl PostgresUserRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl UserRepository for PostgresUserRepository {
    async fn create(&self, user: User) -> Result<User, DomainError> {
        let row: UserRow = sqlx::query_as(
            "INSERT INTO users (username, email, password_hash) VALUES ($1, $2, $3) RETURNING *",
        )
        .bind(user.username.as_str())
        .bind(user.email.as_str())
        .bind(user.password_hash.as_str())
        .fetch_one(&self.pool)
        .await
        .map_err(|e| map_db_error(e, "user already exists"))?;

        row.try_into()
    }

    async fn find_by_username(&self, username: &str) -> Result<Option<User>, DomainError> {
        let row: Option<UserRow> = sqlx::query_as("SELECT * FROM users WHERE username = $1")
            .bind(username)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| {
                error!("users: find_by_username db error: {:?}", e);
                DomainError::Internal("database error".to_string())
            })?;

        let user = match row {
            None => None,
            Some(u) => Some(u.try_into()?),
        };

        Ok(user)
    }

    async fn find_by_id(&self, id: i64) -> Result<Option<User>, DomainError> {
        let row: Option<UserRow> = sqlx::query_as("SELECT * FROM users WHERE id = $1")
            .bind(id)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| {
                error!("users: find_by_username db error: {:?}", e);
                DomainError::Internal("database error".to_string())
            })?;

        let user = match row {
            None => None,
            Some(u) => Some(u.try_into()?),
        };

        Ok(user)
    }
}
