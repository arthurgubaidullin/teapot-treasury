use sqlx::FromRow;

#[derive(Debug, FromRow)]
pub struct AccountRecord {
    id: Box<str>,
    name: Box<str>,
    balance: i64,
}

impl From<rules::Account> for AccountRecord {
    fn from(account: rules::Account) -> Self {
        Self {
            id: account.id().into(),
            name: account.name().into(),
            balance: account.balance(),
        }
    }
}

impl rules::AccountData for AccountRecord {
    fn id(&self) -> &str {
        &self.id
    }

    fn name(&self) -> &str {
        &self.name
    }

    fn balance(&self) -> i64 {
        self.balance
    }
}
