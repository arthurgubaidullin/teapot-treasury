use crate::{Service, ServiceError};
use repository::Repository;
use rules::Donation;

impl<R> Service<R>
where
    R: Repository,
    Self: Send + Sync,
{
    pub async fn get_donations(&self) -> Result<Vec<Donation>, ServiceError> {
        self.repository().get_donations().await.map_err(|error| {
            tracing::error!(error);

            ServiceError::InternalError
        })
    }
}
