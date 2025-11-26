use crate::Person;

pub trait PersonData
where
    Self: Send + Sync,
{
    fn name(&self) -> &str;
}

impl PersonData for Person
where
    Self: Send + Sync + Clone,
{
    fn name(&self) -> &str {
        self.name()
    }
}
