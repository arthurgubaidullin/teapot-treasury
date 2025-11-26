use rules::PersonData;
use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;

#[derive(Debug, FromRow, Serialize, Deserialize)]
pub struct PersonField {
    pub(crate) name: Box<str>,
}

impl PersonField {
    pub fn new(name: &str) -> Self {
        Self { name: name.into() }
    }
}

impl PersonData for PersonField {
    fn name(&self) -> &str {
        &self.name
    }
}

impl From<rules::Person> for PersonField {
    fn from(person: rules::Person) -> Self {
        Self::new(person.name())
    }
}
