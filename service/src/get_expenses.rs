use crate::{Service, ServiceError};
use repository::Repository;
use rules::Expense;

impl<R> Service<R>
where
    R: Repository,
    Self: Send + Sync,
{
    pub async fn get_expenses(&self) -> Result<Vec<Expense>, ServiceError> {
        self.repository().get_expenses().await.map_err(|error| {
            tracing::error!(error);

            ServiceError::InternalError
        })
    }
}
