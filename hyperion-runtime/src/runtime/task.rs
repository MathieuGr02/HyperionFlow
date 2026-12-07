use std::sync::{Arc, atomic::AtomicBool};

use hyperion_core::components::{component::Component, task::Task};

use crate::{
    config::{
        comm::{
            ControlChannelReceiver, ControlChannelSender, EventChannelReceiver, EventChannelSender,
        },
        processor::Processor,
        trigger::TriggerType,
    },
    runtime::{
        engine::EngineError,
        runnable::{Runnable, ToRunnable},
    },
};

pub type RuntimeTask = Task<
    ControlChannelReceiver,
    EventChannelSender,
    EventChannelReceiver,
    ControlChannelSender,
    Processor,
    TriggerType,
>;

impl Runnable for RuntimeTask {
    type Output = Result<(), EngineError>;

    fn run(&mut self) -> Self::Output {
        self.main_loop()?;
        Ok(())
    }
}

impl ToRunnable for RuntimeTask {
    fn to_runnable(self) -> Box<dyn Runnable<Output = Self::Output>> {
        let runnable: Box<dyn Runnable<Output = Self::Output>> = Box::new(self);
        runnable
    }
}
