use crate::{Amount, Person, id::Id};
use std::fmt::{self, Debug};

#[derive(Debug, Clone)]
pub struct Donation
where
    Self: Send + Sync,
{
    id: Id,
    from: Person,
    amount: Amount,
}

impl Donation
where
    Self: Send + Sync,
{
    #[must_use]
    pub const fn new(id: Id, from: Person, amount: Amount) -> Self {
        Self { id, from, amount }
    }

    #[must_use]
    pub fn from(&self) -> Person {
        self.from.clone()
    }

    #[must_use]
    pub fn amount(&self) -> i64 {
        self.amount.clone().into()
    }

    #[must_use]
    pub fn id(&self) -> &str {
        self.id.as_ref()
    }
}

impl fmt::Display for Donation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Donation (id={})", self.id())
    }
}
