pub trait ExpenseData {
    fn id(&self) -> &str;
    fn amount(&self) -> i64;
}
