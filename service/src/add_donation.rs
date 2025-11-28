use crate::{NewDonation, Service, service_error::ServiceError};
use repository::Repository;
use rules::{Donation, Person};

impl<R> Service<R>
where
    R: Repository,
    Self: Send + Sync,
{
    pub async fn add_donation(
        &self,
        new_donation: &impl NewDonation,
    ) -> Result<Donation, ServiceError> {
        let donation = self.add_donation_to_repository(new_donation).await?;

        self.transfer_funds("persons", "treasury", new_donation.amount())
            .await
            .map_err(|error| {
                tracing::error!(error);

                ServiceError::InternalError
            })?;

        Ok(donation)
    }

    async fn add_donation_to_repository(
        &self,
        new_donation: &impl NewDonation,
    ) -> Result<Donation, ServiceError> {
        let from_person = Person::new(new_donation.from_person());

        let donation = Donation::new(
            new_donation.id(),
            from_person.clone(),
            new_donation.amount(),
        );

        let donation = self
            .repository()
            .add_donation(donation.clone())
            .await
            .map_err(|error| {
                tracing::error!(error);

                ServiceError::InternalError
            })?
            .ok_or_else(|| {
                ServiceError::AlreadyExists(format!("Donation (id={})", donation.id()))
            })?;

        Ok(donation)
    }
}
