use crate::{NewExpense, Service, ServiceError};
use repository::Repository;
use rules::{Amount, Expense, Id};

impl<R> Service<R>
where
    R: Repository,
    Self: Send + Sync,
{
    pub async fn add_expense(
        &self,
        new_expense: &impl NewExpense,
    ) -> Result<Expense, ServiceError> {
        let expense = self.add_expense_to_repository(new_expense).await?;

        self.transfer_funds("treasury", "teapot", new_expense.amount())
            .await?;

        Ok(expense)
    }

    async fn add_expense_to_repository(
        &self,
        new_expense: &impl NewExpense,
    ) -> Result<Expense, ServiceError> {
        let id = Id::new(new_expense.id())?;

        let amount = Amount::new(new_expense.amount())?;

        let expense = Expense::new(id, amount);

        let expense = self
            .repository()
            .add_expense(expense.clone())
            .await
            .map_err(|error| {
                tracing::error!(error);

                ServiceError::InternalError
            })?
            .ok_or_else(|| ServiceError::AlreadyExists(format!("Expense (id={})", expense.id())))?;

        Ok(expense)
    }
}
