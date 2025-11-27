use crate::Service;
use repository::Repository;
use rules::Account;
use std::error::Error;

impl<R> Service<R>
where
    R: Repository,
    Self: Send + Sync,
{
    pub async fn get_treasury_account(&self) -> Result<Account, Box<dyn Error>> {
        let account = self
            .repository()
            .get_account("treasury")
            .await?
            .unwrap_or_else(|| Account::new("treasury", "", 0));

        Ok(account)
    }
}
