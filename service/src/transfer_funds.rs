use crate::{Service, ServiceError};
use repository::Repository;
use rules::Account;

impl<R> Service<R>
where
    R: Repository,
    Self: Send + Sync,
{
    pub async fn transfer_funds(
        &self,
        from: &str,
        to: &str,
        amount: i64,
    ) -> Result<(), ServiceError> {
        let (from, to) = futures::join!(
            self.get_or_create_account(from),
            self.get_or_create_account(to)
        );

        let from = from?.withdraw(amount);
        let to = to?.deposit(amount);

        self.repository()
            .update_accounts(vec![to, from])
            .await
            .map_err(|error| {
                tracing::error!(error);

                ServiceError::InternalError
            })?;

        Ok(())
    }

    async fn get_or_create_account(&self, id: &str) -> Result<Account, ServiceError> {
        let account = self.repository().get_account(id).await.map_err(|error| {
            tracing::error!(error);

            ServiceError::InternalError
        })?;

        let account = if let Some(account) = account {
            account
        } else {
            let account = Account::new(id, 0);

            self.repository()
                .create_account(account.clone())
                .await
                .map_err(|error| {
                    tracing::error!(error);

                    ServiceError::InternalError
                })?;

            account
        };

        Ok(account)
    }
}
