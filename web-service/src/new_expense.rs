use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct NewExpense {
    id: Box<str>,
    amount: i64,
}

impl service::NewExpense for NewExpense {
    fn id(&self) -> &str {
        &self.id
    }

    fn amount(&self) -> i64 {
        self.amount
    }
}
