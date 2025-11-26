use std::{error::Error, future::Future};

pub trait Repository
where
    Self: Send + Sync + Clone,
{
    fn add_donation(
        &self,
        donation: rules::Donation,
    ) -> impl Future<Output = Result<(), Box<dyn Error>>> + Send;

    fn get_donation(
        &self,
        id: &str,
    ) -> impl Future<Output = Result<Option<rules::Donation>, Box<dyn Error>>> + Send;
}
