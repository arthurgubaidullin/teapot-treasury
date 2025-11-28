use crate::{NewExpense, Service, ServiceError};
use repository::Repository;
use rules::Expense;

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
            .await
            .map_err(|error| {
                tracing::error!(error);

                ServiceError::InternalError
            })?;

        Ok(expense)
    }

    async fn add_expense_to_repository(
        &self,
        new_expense: &impl NewExpense,
    ) -> Result<Expense, ServiceError> {
        let expense = Expense::new(new_expense.id(), new_expense.amount());

        self.repository()
            .add_expense(expense.clone())
            .await
            .map_err(|error| {
                tracing::error!(error);

                ServiceError::InternalError
            })?;

        Ok(expense)
    }
}
