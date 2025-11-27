use crate::{NewExpense, Service};
use repository::Repository;
use rules::Expense;
use std::error::Error;

impl<R> Service<R>
where
    R: Repository,
    Self: Send + Sync,
{
    pub async fn add_expense(&self, new_expense: &impl NewExpense) -> Result<(), Box<dyn Error>> {
        let _ = self.add_expense_to_repository(new_expense).await?;

        self.transfer_funds("treasury", "teapot", new_expense.amount())
            .await?;

        Ok(())
    }

    async fn add_expense_to_repository(
        &self,
        new_expense: &impl NewExpense,
    ) -> Result<Expense, Box<dyn Error>> {
        let expense = Expense::new(new_expense.id(), new_expense.amount());

        self.repository().add_expense(expense.clone()).await?;

        Ok(expense)
    }
}
