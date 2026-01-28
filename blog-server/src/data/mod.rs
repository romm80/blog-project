use crate::domain::error::DomainError;
use sqlx::Error;
use tracing::error;

pub mod post_repository;
pub mod user_repository;

pub const UNIQUE_VIOLATION_CODE: &str = "23505";

pub fn map_db_error(e: Error, conflict_msg: &str) -> DomainError {
    match e {
        Error::Database(db_err) if db_err.code() == Some(UNIQUE_VIOLATION_CODE.into()) => {
            DomainError::Conflict(conflict_msg.to_string())
        }
        e => {
            error!("map_db_error: database error: {:?}", e);
            DomainError::Internal("database error".to_string())
        }
    }
}
