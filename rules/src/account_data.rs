pub trait AccountData {
    fn id(&self) -> &str;
    fn name(&self) -> &str;
    fn balance(&self) -> i64;
}
