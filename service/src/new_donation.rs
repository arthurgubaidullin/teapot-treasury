pub trait NewDonation
where
    Self: Sync,
{
    fn id(&self) -> &str;
    #[allow(clippy::wrong_self_convention)]
    fn from_person(&self) -> &str;
    fn amount(&self) -> i64;
}
