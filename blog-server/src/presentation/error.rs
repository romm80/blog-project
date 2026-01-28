use crate::domain::error::DomainError;
use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use tonic::Status;

pub struct AppError(DomainError);

impl From<DomainError> for AppError {
    fn from(e: DomainError) -> Self {
        Self(e)
    }
}

#[derive(Serialize)]
struct ErrorResponse {
    error: String,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, error) = match self.0 {
            DomainError::Validation(error) => (StatusCode::BAD_REQUEST, error.to_string()),
            DomainError::Internal(error) => (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()),
            DomainError::Authentication(error) => (StatusCode::UNAUTHORIZED, error.to_string()),
            DomainError::Conflict(error) => (StatusCode::CONFLICT, error.to_string()),
            DomainError::NotFound(error) => (StatusCode::NOT_FOUND, error.to_string()),
            DomainError::Forbidden(error) => (StatusCode::FORBIDDEN, error.to_string()),
        };
        let body = Json(ErrorResponse { error });
        (status, body).into_response()
    }
}

impl From<DomainError> for Status {
    fn from(e: DomainError) -> Self {
        match e {
            DomainError::Validation(e) => Status::invalid_argument(e.to_string()),
            DomainError::Authentication(e) => Status::unauthenticated(e.to_string()),
            DomainError::Conflict(e) => Status::already_exists(e.to_string()),
            DomainError::NotFound(e) => Status::not_found(e.to_string()),
            DomainError::Internal(e) => Status::internal(e.to_string()),
            DomainError::Forbidden(e) => Status::permission_denied(e.to_string()),
        }
    }
}
