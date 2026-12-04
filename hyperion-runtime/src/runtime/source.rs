use std::sync::{Arc, atomic::AtomicBool};

use hyperion_core::components::{component::Component, source::Source};

use crate::{
    config::{
        comm::{BatchChannelSender, ControlChannelReceiver, EventChannelSender},
        consumer::Consumer,
        deserializer::DeserializerType,
    },
    runtime::{engine::EngineError, runnable::Runnable},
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

impl Into<Box<dyn Runnable<Output = Result<(), EngineError>>>> for RuntimeSource {
    fn into(self) -> Box<dyn Runnable<Output = Result<(), EngineError>>> {
        let runnable: Box<dyn Runnable<Output = Result<(), EngineError>>> = Box::new(self);
        runnable
    }
}
