use crate::person_data::PersonData;
use crate::{Donation, DonationData, Error, Id, Person};

pub fn recreate_donation(data: &impl DonationData) -> Result<Donation, Error> {
    let id = Id::new(data.id())?;

    let person = Person::new(data.from().name())?;

    Ok(Donation::new(id, person, data.amount()))
}
