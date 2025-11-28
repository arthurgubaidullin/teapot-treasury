use crate::{DonationData, Person};
use std::{
    fmt::{self},
    sync::Arc,
};

#[derive(Debug, Clone)]
pub struct Donation
where
    Self: Send + Sync,
{
    id: Arc<str>,
    from: Person,
    amount: i64,
}

impl Donation
where
    Self: Send + Sync,
{
    #[must_use]
    pub fn new(id: &str, from: Person, amount: i64) -> Self {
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
    pub const fn amount(&self) -> i64 {
        self.amount
    }

    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }
}

impl<T: DonationData> From<&T> for Donation {
    fn from(donation: &T) -> Self {
        Self::new(
            donation.id(),
            Person::from(donation.from()),
            donation.amount(),
        )
    }
}

impl fmt::Display for Donation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Donation (id={})", self.id())
    }
}
