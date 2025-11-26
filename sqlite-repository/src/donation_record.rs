use crate::person_field::PersonField;
use rules::DonationData;
use sqlx::{FromRow, types::Json};

#[derive(Debug, FromRow)]
pub struct DonationRecord {
    pub(crate) id: Box<str>,
    pub(crate) from_person: Json<PersonField>,
    pub(crate) amount: i64,
}

impl From<rules::Donation> for DonationRecord {
    fn from(donation: rules::Donation) -> Self {
        Self {
            id: donation.id().into(),
            from_person: Json(PersonField::from(donation.from())),
            amount: donation.amount(),
        }
    }
}

impl DonationData for DonationRecord {
    fn id(&self) -> &str {
        &self.id
    }

    fn from(&self) -> &impl rules::PersonData {
        &self.from_person.0
    }

    fn amount(&self) -> i64 {
        self.amount
    }
}
