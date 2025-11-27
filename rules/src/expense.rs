use crate::ExpenseData;
use std::sync::Arc;

#[derive(Debug, Clone)]
pub struct Expense
where
    Self: Send + Sync,
{
    id: Arc<str>,
    amount: i64,
}

impl Expense
where
    Self: Send + Sync,
{
    #[must_use]
    pub fn new(id: &str, amount: i64) -> Self {
        Self {
            id: id.into(),
            amount,
        }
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

impl<T: ExpenseData> From<&T> for Expense {
    fn from(data: &T) -> Self {
        Self::new(data.id(), data.amount())
    }
}
