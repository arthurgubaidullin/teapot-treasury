use crate::{Donation, PersonData};

pub trait DonationData {
    fn id(&self) -> &str;
    fn from(&self) -> impl PersonData;
    fn amount(&self) -> u32;
}

impl DonationData for Donation {
    fn id(&self) -> &str {
        self.id()
    }

    fn from(&self) -> impl PersonData {
        self.from()
    }

    fn amount(&self) -> u32 {
        self.amount()
    }
}
