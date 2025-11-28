use crate::service_error::details::ErrorDetails;
use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;
use service::ServiceError;

#[derive(Debug, Serialize)]
pub enum InnerError {
    InternalServerError(ErrorDetails),
    Conflict(ErrorDetails),
    PreconditionFailed(ErrorDetails),
}

impl From<service::ServiceError> for InnerError {
    fn from(error: service::ServiceError) -> Self {
        match error {
            ServiceError::InternalError => Self::InternalServerError(ErrorDetails::from(error)),
            ServiceError::AlreadyExists(_) => Self::Conflict(ErrorDetails::from(error)),
            ServiceError::PreconditionFailed(_) => {
                Self::PreconditionFailed(ErrorDetails::from(error))
            }
        }
    }
}

impl IntoResponse for InnerError {
    fn into_response(self) -> Response {
        let status_and_messages = match self {
            Self::InternalServerError(error) => (StatusCode::INTERNAL_SERVER_ERROR, error),
            Self::Conflict(error) => (StatusCode::CONFLICT, error),
            Self::PreconditionFailed(error) => (StatusCode::PRECONDITION_FAILED, error),
        };

        status_and_messages.into_response()
    }
}
