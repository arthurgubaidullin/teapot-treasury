use crate::PersonData;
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
    #[must_use]
    pub fn new(name: &str) -> Self {
        Self { name: name.into() }
    }

    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }
}

impl<T: PersonData> From<&T> for Person {
    fn from(data: &T) -> Self {
        Self::new(data.name())
    }
}
