use crate::{Service, ServiceError};
use repository::Repository;
use rules::Account;

impl<R> Service<R>
where
    R: Repository,
    Self: Send + Sync,
{
    pub async fn get_treasury_account(&self) -> Result<Account, ServiceError> {
        let account = self
            .repository()
            .get_account("treasury")
            .await
            .map_err(|error| {
                tracing::error!(error);

                ServiceError::InternalError
            })?
            .unwrap_or_else(|| Account::new("treasury", 0));

        Ok(account)
    }
}
