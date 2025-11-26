use crate::PersonData;

pub trait DonationData {
    fn id(&self) -> &str;
    fn from(&self) -> &impl PersonData;
    fn amount(&self) -> i64;
}
