use reqwest::StatusCode;
use thiserror::Error;
use tonic::{Code, Response, Status};

#[derive(Debug, Error)]
pub enum Error {
    #[error("http error: {0}")]
    Http(#[from] reqwest::Error),
    #[error("grpc error: {0}")]
    Grpc(String),
    #[error("validation failed: {0}")]
    Validation(String),
    #[error("authentication failed: {0}")]
    Authentication(String),
    #[error("conflict: {0}")]
    Conflict(String),
    #[error("not found: {0}")]
    NotFound(String),
    #[error("internal error: {0}")]
    Internal(String),
    #[error("forbidden: {0}")]
    Forbidden(String),
}

pub fn map_http_error(code: StatusCode, text: String) -> Error {
    match code {
        StatusCode::BAD_REQUEST => Error::Validation(text),
        StatusCode::INTERNAL_SERVER_ERROR => Error::Internal(text),
        StatusCode::UNAUTHORIZED => Error::Authentication(text),
        StatusCode::CONFLICT => Error::Conflict(text),
        StatusCode::NOT_FOUND => Error::NotFound(text),
        StatusCode::FORBIDDEN => Error::Forbidden(text),
        _ => Error::Internal(text),
    }
}

pub fn map_grpc_error<T>(resp: Result<Response<T>, Status>) -> Result<T, Error> {
    match resp {
        Ok(r) => Ok(r.into_inner()),
        Err(status) => Err(match status.code() {
            Code::InvalidArgument => Error::Validation(status.to_string()),
            Code::Unauthenticated => Error::Authentication(status.to_string()),
            Code::AlreadyExists => Error::Conflict(status.to_string()),
            Code::NotFound => Error::NotFound(status.to_string()),
            Code::Internal => Error::Internal(status.to_string()),
            Code::PermissionDenied => Error::Forbidden(status.to_string()),
            _ => Error::Internal(status.to_string()),
        }),
    }
}
