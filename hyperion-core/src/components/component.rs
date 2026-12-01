use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

pub trait Component {
    type Output;
    type Error;

    fn main_loop(&mut self) -> Result<Self::Output, Self::Error>;
}

pub trait ComponentContext {
    fn is_shutdown(&self) -> bool;
}

#[derive(Debug, Default)]
pub struct DefaultComponentContext {
    shutdown: Arc<AtomicBool>,
}
impl ComponentContext for DefaultComponentContext {
    fn is_shutdown(&self) -> bool {
        self.shutdown.load(Ordering::SeqCst)
    }
}
