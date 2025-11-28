use crate::{Person, id::Id};
use std::fmt::{self, Debug};

#[derive(Debug, Clone)]
pub struct Donation
where
    Self: Send + Sync,
{
    id: Id,
    from: Person,
    amount: i64,
}

impl Donation
where
    Self: Send + Sync,
{
    #[must_use]
    pub const fn new(id: Id, from: Person, amount: i64) -> Self {
        Self { id, from, amount }
    }

    #[must_use]
    pub fn from(&self) -> Person {
        self.from.clone()
    }

    #[must_use]
    pub const fn amount(&self) -> i64 {
        self.amount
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
