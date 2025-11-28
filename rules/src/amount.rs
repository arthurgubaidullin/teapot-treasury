use crate::Error;

#[derive(Debug, Clone)]
pub struct Amount
where
    Self: Send + Sync,
{
    value: i64,
}

impl Amount
where
    Self: Send + Sync,
{
    pub fn new(value: i64) -> Result<Self, Error> {
        if value < 1 {
            return Err(Error::new("amount is below zero"));
        }

        Ok(Self { value })
    }
}

impl AsRef<i64> for Amount {
    fn as_ref(&self) -> &i64 {
        &self.value
    }
}

impl From<Amount> for i64 {
    fn from(amount: Amount) -> Self {
        amount.value
    }
}
