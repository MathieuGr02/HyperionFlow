use thiserror::Error;
use tracing::{error, info, trace};

use crate::{
    components::{
        comm::duplex::DuplexChannel,
        component::{Component, ComponentContext, DefaultComponentContext},
        log::checkpoint::Checkpoint,
        trigger::{Trigger, TriggerAction},
    },
    message::{control_message::ControlMessage, event::EventMessage, process::ProcessMessage},
};

#[derive(Debug, Error)]
pub enum TaskError {}

pub struct Task<TGT, SRC, PRC, T, Ctx: ComponentContext = DefaultComponentContext> {
    target_channel: TGT,
    source_channel: SRC,
    processor_channel: PRC,
    trigger: T,
    checkpoint: Checkpoint,
    ctx: Ctx,
}

impl<TGT, SRC, PRC, T> Task<TGT, SRC, PRC, T>
where
    TGT: DuplexChannel<Vec<EventMessage>, ControlMessage>,
    SRC: DuplexChannel<ControlMessage, Vec<EventMessage>>,
    PRC: DuplexChannel<ProcessMessage, ControlMessage>,
    T: Trigger,
{
    pub fn new(
        target_channel: TGT,
        source_channel: SRC,
        processor_channel: PRC,
        trigger: T,
        checkpoint: Checkpoint,
    ) -> Result<Self, ()> {
        Ok(Task {
            target_channel,
            source_channel,
            processor_channel,
            trigger,
            checkpoint,
            ctx: DefaultComponentContext::default(),
        })
    }
}

impl<TGT, SRC, PRC, T> Component for Task<TGT, SRC, PRC, T>
where
    TGT: DuplexChannel<Vec<EventMessage>, ControlMessage>,
    SRC: DuplexChannel<ControlMessage, Vec<EventMessage>>,
    PRC: DuplexChannel<ProcessMessage, ControlMessage>,
    T: Trigger,
{
    type Output = ();
    type Error = TaskError;

    /// Loop has the following flow structure:
    /// Receive all event messages
    ///       |
    ///       V
    /// Check trigger action -> Fire -> Process, write checkpoint, Reset trigger -> Send event to target -> Receive control from target
    ///       |
    ///    Continue
    ///       |
    ///       V
    /// Send control message to source
    ///       |
    ///       V
    /// Next iteration
    fn main_loop(&mut self) -> Result<Self::Output, Self::Error> {
        trace!("Starting");

        loop {
            if self.ctx.is_shutdown() {
                info!("Shutting down");
                break;
            }

            trace!("Receiving event message from source");
            let res = self
                .source_channel
                .receive_all()
                .map(|inner| inner.into_iter().flatten().collect::<Vec<EventMessage>>());

            trace!("Finished receiving event message from source");
            let events = match res {
                Ok(events) => events,
                Err(e) => {
                    error!(error = %e, "Error receiving event messages");
                    if let Err(e) = self.source_channel.send(ControlMessage::NACK) {
                        error!(error = %e, "Error sending control message");
                    }
                    continue;
                }
            };

            for event in events {
                let res = self.trigger.on_event(event.as_event_record());
                if let Err(e) = res {
                    error!(error = %e, "Error during event handling");
                    continue;
                }

                let action = res.unwrap();

                if let TriggerAction::Fire(m) = action {
                    if let Err(e) = self.checkpoint.stage_checkpoint(&event.position) {
                        error!(error = %e, "Error staging task checkpoint file");
                    }

                    if let Err(e) = self.processor_channel.send(m) {
                        error!(error = %e, "Error sending processing message to processor");
                        continue;
                    }

                    if let Err(e) = self.checkpoint.write_checkpoint() {
                        error!(error = %e, "Error writing task checkpoint file");
                    }

                    self.trigger.reset();

                    trace!("Sending event message to target");
                    if let Err(e) = self.target_channel.send(vec![event]) {
                        error!(error = %e, "Error while sending event message");
                    }
                    trace!("Finished sending event message to target");

                    let res = self.target_channel.receive();
                    trace!(control = ?res)
                }
            }

            trace!("Sending control message to source");
            if let Err(e) = self.source_channel.send(ControlMessage::ACK) {
                error!(error = %e, "Error sending control message");
            }
            trace!("Finished sending control message to source");
        }

        Ok(())
    }
}
