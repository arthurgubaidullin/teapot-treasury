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
        let donation = self.add_donation_to_repository(new_donation).await?;

        self.transfer_funds(donation.from().name(), "treasury", new_donation.amount())
            .await?;

        Ok(())
    }

    async fn add_donation_to_repository(
        &self,
        new_donation: &impl NewDonation,
    ) -> Result<Donation, Box<dyn Error>> {
        let from_person = Person::new(new_donation.from_person());

        let donation = Donation::new(
            new_donation.id(),
            from_person.clone(),
            new_donation.amount(),
        );

        self.repository().add_donation(donation.clone()).await?;

        Ok(donation)
    }
}
