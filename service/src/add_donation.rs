use crate::{NewDonation, Service};
use repository::Repository;
use rules::{Donation, Person};
use std::error::Error;

impl<R> Service<R>
where
    R: Repository,
    Self: Send + Sync,
{
    pub async fn add_donation(
        &self,
        new_donation: &impl NewDonation,
    ) -> Result<(), Box<dyn Error>> {
        let from_person = Person::new(new_donation.from_person());

        let donation = Donation::new(new_donation.id(), from_person, new_donation.amount());

        self.repository().add_donation(donation).await?;

        Ok(())
    }
}
