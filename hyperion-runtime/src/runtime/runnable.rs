pub trait ToRunnable: Runnable {
    fn to_runnable(self) -> Box<dyn Runnable<Output = Self::Output>>;
}

pub trait Runnable: Send + 'static {
    type Output: Send;
    fn run(&mut self) -> Self::Output;
}
