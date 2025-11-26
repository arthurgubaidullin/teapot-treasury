use crate::Service;
use repository::Repository;
use rules::Donation;
use std::error::Error;

impl<R> Service<R>
where
    R: Repository,
    Self: Send + Sync,
{
    pub async fn get_donations(&self) -> Result<Vec<Donation>, Box<dyn Error>> {
        self.repository().get_donations().await
    }
}
