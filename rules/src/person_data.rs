pub trait PersonData
where
    Self: Send + Sync,
{
    fn name(&self) -> &str;
}
