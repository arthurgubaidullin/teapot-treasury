use rules::ExpenseData;
use sqlx::FromRow;

#[derive(Debug, FromRow)]
pub struct ExpenseRecord {
    pub(crate) id: Box<str>,
    pub(crate) amount: i64,
}

impl From<rules::Expense> for ExpenseRecord {
    fn from(expense: rules::Expense) -> Self {
        Self {
            id: expense.id().into(),
            amount: expense.amount(),
        }
    }
}

impl ExpenseData for ExpenseRecord {
    fn id(&self) -> &str {
        &self.id
    }

    fn amount(&self) -> i64 {
        self.amount
    }
}
