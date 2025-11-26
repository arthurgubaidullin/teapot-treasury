use crate::AccountData;
use std::sync::Arc;

#[derive(Debug, Clone)]
pub struct Account {
    id: Arc<str>,
    name: Arc<str>,
    balance: i64,
}

impl Account {
    #[must_use]
    pub fn new(id: &str, name: &str, balance: i64) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            balance,
        }
    }

    #[must_use]
    pub fn deposit(self, amount: i64) -> Self {
        if amount <= 0 {
            return self;
        }

        let balance = self.balance + amount;

        Self::new(&self.id, &self.name, balance)
    }

    #[must_use]
    pub fn withdraw(self, amount: i64) -> Self {
        if amount <= 0 {
            return self;
        }

        let balance = self.balance - amount;

        Self::new(&self.id, &self.name, balance)
    }

    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    #[must_use]
    pub const fn balance(&self) -> i64 {
        self.balance
    }
}

impl<T: AccountData> From<&T> for Account {
    fn from(data: &T) -> Self {
        Self::new(data.id(), data.name(), data.balance())
    }
}
