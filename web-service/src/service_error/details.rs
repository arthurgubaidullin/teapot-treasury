use axum::{
    Json,
    response::{IntoResponse, Response},
};
use serde::Serialize;
use service::ServiceError;

#[derive(Debug, Serialize)]
pub struct ErrorDetails {
    pub messages: Vec<Box<str>>,
}

impl ErrorDetails {
    pub(crate) fn new(messages: Vec<&str>) -> Self {
        Self {
            messages: messages.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<ServiceError> for ErrorDetails {
    fn from(error: ServiceError) -> Self {
        match error {
            ServiceError::InternalError
            | ServiceError::AlreadyExists(_)
            | ServiceError::PreconditionFailed(_) => Self::new(vec![&error.to_string()]),
        }
    }
}

impl IntoResponse for ErrorDetails {
    fn into_response(self) -> Response {
        Json(self).into_response()
    }
}
