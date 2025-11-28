use crate::person_data::PersonData;
use crate::{Amount, Donation, DonationData, Error, Id, Person};

pub fn recreate_donation(data: &impl DonationData) -> Result<Donation, Error> {
    let id = Id::new(data.id())?;

    let person = Person::new(data.from().name())?;

    let amount = Amount::new(data.amount())?;

    Ok(Donation::new(id, person, amount))
}
