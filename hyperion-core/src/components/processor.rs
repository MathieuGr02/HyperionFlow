use tracing::{error, trace};

use crate::{
    components::{
        component::{Component, ComponentContext, DefaultComponentContext},
        receiver::Receiver,
        sender::Sender,
        store::{error::StoreError, processor::StoreProcessor},
    },
    message::{control_message::ControlMessage, process::ProcessMessage},
};

pub struct ProcessorComponent<P, S, R, Ctx: ComponentContext = DefaultComponentContext> {
    processor: P,
    sender: S,
    receiver: R,
    ctx: Ctx,
}

impl<P, S, R> ProcessorComponent<P, S, R>
where
    P: StoreProcessor,
    S: Sender<ControlMessage>,
    R: Receiver<ProcessMessage>,
{
    pub fn new(processor: P, sender: S, receiver: R) -> Self {
        Self {
            processor,
            sender,
            receiver,
            ctx: DefaultComponentContext::default(),
        }
    }
}

impl<P, S, R> Component for ProcessorComponent<P, S, R>
where
    P: StoreProcessor,
    S: Sender<ControlMessage>,
    R: Receiver<ProcessMessage>,
{
    type Output = ();

    type Error = StoreError;

    fn main_loop(&mut self) -> Result<Self::Output, Self::Error> {
        loop {
            let message = match self.receiver.receive() {
                Ok(message) => message,
                Err(e) => {
                    error!(error = %e, "Error receiving process message");
                    continue;
                }
            };

            trace!(action = ?message, "Triggering processor");
            if let Err(e) = self.processor.process(message) {
                error!(error = %e, "Error while executing task operation");
            }

            trace!("Sending event message to target");
            if let Err(e) = self.target_sender.send(vec![event]) {
                error!(error = %e, "Error while sending event message");
            }
            trace!("Finished sending event message to target");

            let res = self.target_receiver.receive();
            trace!(control = ?res);
        }
    }
}
