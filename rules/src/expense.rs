use crate::{Amount, Id};

#[derive(Debug, Clone)]
pub struct Expense
where
    Self: Send + Sync,
{
    id: Id,
    amount: Amount,
}

impl Expense
where
    Self: Send + Sync,
{
    #[must_use]
    pub const fn new(id: Id, amount: Amount) -> Self {
        Self { id, amount }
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
