pub trait DatabaseType {
    const NAME: &str;
    const PLACEHOLDER: &str;

    fn current_timestamp_function(&self) -> String;
}
