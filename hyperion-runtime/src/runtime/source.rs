use std::sync::{Arc, atomic::AtomicBool};

use hyperion_core::components::{component::Component, source::Source};

use crate::{
    config::{
        comm::{BatchChannelSender, ControlChannelReceiver, EventChannelSender},
        consumer::Consumer,
        deserializer::DeserializerType,
    },
    runtime::{
        engine::EngineError,
        runnable::{Runnable, ToRunnable},
    },
};

pub type RuntimeSource = Source<
    Consumer,
    DeserializerType,
    BatchChannelSender,
    EventChannelSender,
    ControlChannelReceiver,
>;

impl Runnable for RuntimeSource {
    type Output = Result<(), EngineError>;

    fn run(&mut self) -> Self::Output {
        self.main_loop()?;
        Ok(())
    }
}

impl ToRunnable for RuntimeSource {
    fn to_runnable(self) -> Box<dyn Runnable<Output = Self::Output>> {
        let runnable: Box<dyn Runnable<Output = Self::Output>> = Box::new(self);
        runnable
    }
}
