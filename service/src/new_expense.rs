pub trait NewExpense
where
    Self: Sync,
{
    fn id(&self) -> &str;
    fn amount(&self) -> i64;
}
