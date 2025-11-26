use crate::Service;
use repository::Repository;
use rules::Account;
use std::error::Error;

impl<R> Service<R>
where
    R: Repository,
    Self: Send + Sync,
{
    #[allow(clippy::future_not_send)]
    pub async fn transfer_funds(
        &self,
        from: &str,
        to: &str,
        amount: i64,
    ) -> Result<(), Box<dyn Error>> {
        let (from, to) = futures::join!(
            self.get_or_create_account(from),
            self.get_or_create_account(to)
        );

        let from = from?.withdraw(amount);
        let to = to?.deposit(amount);

        self.repository().update_accounts(vec![to, from]).await?;

        Ok(())
    }

    async fn get_or_create_account(&self, id: &str) -> Result<Account, Box<dyn Error>> {
        let account = self.repository().get_account(id).await?;

        let account = if let Some(account) = account {
            account
        } else {
            let account = Account::new(id, "", 0);

            self.repository().create_account(account.clone()).await?;

            account
        };

        Ok(account)
    }
}
