use std::{error::Error, future::Future};

pub trait Repository
where
    Self: Send + Sync + Clone,
{
    fn add_donation(
        &self,
        donation: rules::Donation,
    ) -> impl Future<Output = Result<Option<rules::Donation>, Box<dyn Error>>> + Send;

    fn get_donation(
        &self,
        id: &str,
    ) -> impl Future<Output = Result<Option<rules::Donation>, Box<dyn Error>>> + Send;

    fn get_donations(
        &self,
    ) -> impl Future<Output = Result<Vec<rules::Donation>, Box<dyn Error>>> + Send;

    fn add_expense(
        &self,
        expense: rules::Expense,
    ) -> impl Future<Output = Result<Option<rules::Expense>, Box<dyn Error>>> + Send;

    fn get_expenses(
        &self,
    ) -> impl Future<Output = Result<Vec<rules::Expense>, Box<dyn Error>>> + Send;

    fn create_account(
        &self,
        account: rules::Account,
    ) -> impl Future<Output = Result<(), Box<dyn Error>>> + Send;

    fn get_account(
        &self,
        id: &str,
    ) -> impl Future<Output = Result<Option<rules::Account>, Box<dyn Error>>> + Send;

    fn get_accounts(
        &self,
    ) -> impl Future<Output = Result<Vec<rules::Account>, Box<dyn Error>>> + Send;

    fn update_accounts(
        &self,
        accounts: Vec<rules::Account>,
    ) -> impl Future<Output = Result<(), Box<dyn Error>>> + Send;
}
