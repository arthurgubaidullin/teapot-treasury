pub trait AccountData {
    fn id(&self) -> &str;
    fn balance(&self) -> i64;
}
