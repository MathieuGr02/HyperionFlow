use thiserror::Error;
use tracing::{Level, error, info, span, trace};

use crate::{
    components::{
        component::{Component, ComponentContext, DefaultComponentContext},
        log::checkpoint::Checkpoint,
        receiver::Receiver,
        sender::Sender,
        store::processor::StoreProcessor,
        trigger::{Trigger, TriggerAction},
    },
    message::{control_message::ControlMessage, event::EventMessage},
};

#[derive(Debug, Error)]
pub enum TaskError {}

pub struct Task<TR, TS, SR, SS, P, T, Ctx: ComponentContext = DefaultComponentContext> {
    target_receiver: TR,
    target_sender: TS,
    source_receiver: SR,
    source_sender: SS,
    processor: P,
    trigger: T,
    checkpoint: Checkpoint,
    ctx: Ctx,
}

impl<TR, TS, SR, SS, P, T> Task<TR, TS, SR, SS, P, T>
where
    TR: Receiver<ControlMessage>,
    TS: Sender<Vec<EventMessage>>,
    SR: Receiver<Vec<EventMessage>>,
    SS: Sender<ControlMessage>,
    P: StoreProcessor<T::ActionType>,
    T: Trigger,
{
    pub fn new(
        processor: P,
        target_receiver: TR,
        target_sender: TS,
        source_receiver: SR,
        source_sender: SS,
        trigger: T,
        checkpoint: Checkpoint,
    ) -> Result<Self, ()> {
        Ok(Task {
            source_sender,
            target_receiver,
            processor,
            target_sender,
            source_receiver,
            trigger,
            checkpoint,
            ctx: DefaultComponentContext::default(),
        })
    }
}

impl<TR, TS, SR, SS, P, T> Component for Task<TR, TS, SR, SS, P, T>
where
    TR: Receiver<ControlMessage>,
    TS: Sender<Vec<EventMessage>>,
    SR: Receiver<Vec<EventMessage>>,
    SS: Sender<ControlMessage>,
    P: StoreProcessor<T::ActionType>,
    T: Trigger,
{
    type Output = ();
    type Error = TaskError;

    fn main_loop(&mut self) -> Result<Self::Output, Self::Error> {
        trace!("Starting");

        loop {
            if self.ctx.is_shutdown() {
                info!("Shutting down");
                break;
            }

            let res = self.source_receiver.receive();
            let events = match res {
                Ok(events) => events,
                Err(e) => {
                    error!(error = %e, "Error receiving event messages");
                    if let Err(e) = self.source_sender.send(ControlMessage::NACK) {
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
                    trace!(action = ?m, "Triggering processor");
                    if let Err(e) = self.processor.process(m) {
                        error!(error = %e, "Error while executing task operation");
                    }

                    if let Err(e) = self.checkpoint.stage_checkpoint(&event.position) {
                        error!(error = %e, "Error staging task checkpoint file");
                    }

                    if let Err(e) = self.checkpoint.write_checkpoint() {
                        error!(error = %e, "Error writing task checkpoint file");
                    }

                    self.trigger.reset();

                    if let Err(e) = self.target_sender.send(vec![event]) {
                        error!(error = %e, "Error while sending event message");
                    }
                }
            }

            if let Err(e) = self.source_sender.send(ControlMessage::ACK) {
                error!(error = %e, "Error sending control message");
            }
        }

        Ok(())
    }
}
