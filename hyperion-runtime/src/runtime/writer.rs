use hyperion_core::{
    batch::Batch,
    components::{component::Component, store::writer::StoreWriter, writer::WriterComponent},
    message::control_message::ControlMessage,
};

use crate::{
    config::comm::{BatchChannelReceiver, ControlChannelSender, DuplexSyncChannel},
    runtime::{
        engine::EngineError,
        runnable::{Runnable, ToRunnable},
    },
};

pub type RuntimeWriter<W> = WriterComponent<W, DuplexSyncChannel<ControlMessage, Batch>>;

impl<W> Runnable for RuntimeWriter<W>
where
    W: StoreWriter + Send + 'static,
{
    type Output = Result<(), EngineError>;

    fn run(&mut self) -> Self::Output {
        self.main_loop()?;
        Ok(())
    }
}

impl<W> ToRunnable for RuntimeWriter<W>
where
    W: StoreWriter + Send + 'static,
{
    fn to_runnable(self) -> Box<dyn Runnable<Output = Self::Output>> {
        let runnable: Box<dyn Runnable<Output = <Self as Runnable>::Output>> = Box::new(self);
        runnable
    }
}
