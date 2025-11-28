use std::{
    error::Error,
    fmt::{self, Debug, Display},
};

#[derive(Debug)]
pub enum ServiceError
where
    Self: Send + Sync,
{
    InternalError,
    AlreadyExists(String),
    PreconditionFailed(String),
}

impl Display for ServiceError
where
    Self: Send + Sync,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InternalError => {
                write!(f, "Internal error.")
            }
            Self::AlreadyExists(entity) => {
                write!(f, "{entity} already exists.")
            }
            Self::PreconditionFailed(cause) => {
                write!(f, "Invalid precondition: {cause}.")
            }
        }
    }
}

impl Error for ServiceError {}

impl From<rules::Error> for ServiceError {
    fn from(error: rules::Error) -> Self {
        Self::PreconditionFailed(error.to_string())
    }
}
