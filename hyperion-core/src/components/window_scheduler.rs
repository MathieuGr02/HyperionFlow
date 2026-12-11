use crate::{
    components::{
        component::{Component, ComponentContext, DefaultComponentContext},
        receiver::Receiver,
        sender::Sender,
        trigger::{Trigger, TriggerError},
    },
    message::{event::EventMessage, process::ProcessMessage},
};
use hyperion_value::Timestamp;
use tracing::error;

use super::trigger::TriggerAction;

pub struct WindowSchedulerComponent<T, R, S, Ctx: ComponentContext = DefaultComponentContext> {
    receiver: R,
    sender: S,
    trigger: T,
    ctx: Ctx,
}

impl<T, R, S> WindowSchedulerComponent<T, R, S>
where
    T: Trigger,
    R: Receiver<Vec<EventMessage>>,
    S: Sender<ProcessMessage>,
{
    pub fn new(receiver: R, sender: S, trigger: T) -> Self {
        Self {
            receiver,
            sender,
            trigger,
            ctx: DefaultComponentContext::default(),
        }
    }
}

impl<T, R, S> Component for WindowSchedulerComponent<T, R, S>
where
    T: Trigger,
    R: Receiver<Vec<EventMessage>>,
    S: Sender<ProcessMessage>,
{
    type Output = ();
    type Error = TriggerError;

    fn main_loop(&mut self) -> Result<Self::Output, Self::Error> {
        loop {
            let current = Timestamp::now();
            match self.trigger.on_processing_time(current) {
                Ok(TriggerAction::Fire(m)) => match self.sender.send(m) {
                    Ok(_) => continue,
                    Err(e) => {
                        error!(error = %e, "Error sending processing message");
                        continue;
                    }
                },
                Ok(TriggerAction::Continue) => continue,
                Err(e) => {
                    error!(error = %e, "Error triggering");
                }
            }
        }
    }
}
