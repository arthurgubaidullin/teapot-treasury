use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct NewDonation {
    id: Box<str>,
    amount: i64,
    from_person: Box<str>,
}

impl service::NewDonation for NewDonation {
    fn id(&self) -> &str {
        &self.id
    }

    fn from_person(&self) -> &str {
        &self.from_person
    }

    fn amount(&self) -> i64 {
        self.amount
    }
}
