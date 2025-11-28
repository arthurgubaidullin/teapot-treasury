use crate::Error;
use std::sync::Arc;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Person
where
    Self: Send + Sync,
{
    name: Arc<str>,
}

impl Person
where
    Self: Send + Sync + Clone,
{
    pub fn new(name: &str) -> Result<Self, Error> {
        if name.is_empty() {
            return Err("name is too short".into());
        }

        Ok(Self { name: name.into() })
    }

    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }
}
