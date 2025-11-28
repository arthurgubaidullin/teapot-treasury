use crate::{Donation, DonationData, Error, Id, Person};

pub fn recreate_donation(data: &impl DonationData) -> Result<Donation, Error> {
    Ok(Donation::new(
        Id::new(data.id())?,
        Person::from(data.from()),
        data.amount(),
    ))
}
