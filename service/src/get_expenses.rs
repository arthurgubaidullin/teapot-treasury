use crate::Service;
use repository::Repository;
use rules::Expense;
use std::error::Error;

impl<R> Service<R>
where
    R: Repository,
    Self: Send + Sync,
{
    pub async fn get_expenses(&self) -> Result<Vec<Expense>, Box<dyn Error>> {
        self.repository().get_expenses().await
    }
}
