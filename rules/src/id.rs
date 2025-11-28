use crate::error::Error;
use std::sync::Arc;

#[derive(Debug, Clone)]
pub struct Id(Arc<str>);

impl Id {
    pub fn new(value: &str) -> Result<Self, Error> {
        if value.is_empty() {
            return Err("Id is too short.".into());
        }

        Ok(Self(value.into()))
    }
}

impl AsRef<str> for Id {
    fn as_ref(&self) -> &str {
        &self.0
    }
}
