use crate::Person;
use std::sync::Arc;

pub struct Donation
where
    Self: Send + Sync,
{
    id: Arc<str>,
    from: Person,
    amount: u32,
}

impl Donation {
    #[must_use]
    pub fn new(id: &str, from: Person, amount: u32) -> Self {
        Self {
            id: id.into(),
            from,
            amount,
        }
    }

    #[must_use]
    pub fn from(&self) -> Person {
        self.from.clone()
    }

    #[must_use]
    pub const fn amount(&self) -> u32 {
        self.amount
    }

    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }
}
