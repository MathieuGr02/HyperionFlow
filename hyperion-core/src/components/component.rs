use std::{
    fmt::Display,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

use crate::{
    batch::Batch,
    components::{receiver::Receiver, sender::Sender},
};

pub enum ControlMessage {
    Ack,
}

pub trait Component {
    type Error: Display;

    fn on_control(&mut self, message: ControlMessage) -> Result<(), Self::Error> {
        Ok(())
    }

    fn on_start(&mut self) -> Result<(), Self::Error> {
        Ok(())
    }

    fn on_stop(&mut self) -> Result<(), Self::Error> {
        Ok(())
    }
}

pub trait DataSourceComponent: Component {
    type Output;

    fn fetch(&mut self) -> Result<Batch<Self::Output>, Self::Error>;
}

pub trait DataHandlerComponent: Component {
    type Input;
    type Output;

    fn on_batch(&mut self, batch: Batch<Self::Input>) -> Result<Self::Output, Self::Error>;
}

pub trait ComponentContext {
    fn is_shutdown(&self) -> bool;
}

pub struct DefaultComponentContext {
    shutdown: Arc<AtomicBool>,
}

impl ComponentContext for DefaultComponentContext {
    fn is_shutdown(&self) -> bool {
        self.shutdown.load(Ordering::SeqCst)
    }
}

/// The SinkComponent type.
///
/// Represents a component at the beginning of a graph, i.e. -> A <=> B ..., where A is the SC consuming from an external system.
pub struct SinkComponent<T, ES, ER, Ctx = DefaultComponentContext>
where
    T: Component,
    ES: Sender<T::Output>,
    ER: Receiver<T::Input>,
{
    component: T,
    // S/R to B
    target_sender: ES,
    target_receiver: ER,
    ctx: Ctx,
}
