use axum::response::{IntoResponse, Response};

#[derive(Debug)]
pub struct ServiceError {
    inner: inner_error::InnerError,
}

impl IntoResponse for ServiceError {
    fn into_response(self) -> Response {
        self.inner.into_response()
    }
}

impl From<service::ServiceError> for ServiceError {
    fn from(value: service::ServiceError) -> Self {
        Self {
            inner: value.into(),
        }
    }
}

mod details;
mod inner_error;
