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
        }
    }
}

impl Error for ServiceError {}
