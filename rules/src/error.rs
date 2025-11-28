use std::{error, fmt};

#[derive(Debug)]
pub struct Error {
    message: Box<str>,
}

impl Error {
    #[must_use]
    pub fn new(message: &str) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl From<&str> for Error {
    fn from(message: &str) -> Self {
        Self::new(message)
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl error::Error for Error {}
