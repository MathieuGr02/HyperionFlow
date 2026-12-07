use thiserror::Error;

use crate::message::{event_record::EventRecord, process::ProcessMessage};

#[derive(Debug)]
pub enum TriggerAction {
    Fire(ProcessMessage),
    Continue,
}

impl TriggerAction {
    /// True if [`TriggerAction`] is `Fire`
    pub fn fire(&self) -> bool {
        matches!(self, Self::Fire(_))
    }

    /// Parse trigger action to [`ProcessMessage`]
    pub fn to_process_message(self) -> Option<ProcessMessage> {
        match self {
            TriggerAction::Fire(m) => Some(m),
            TriggerAction::Continue => None,
        }
    }
}

#[derive(Debug, Error)]
pub enum TriggerError {}

/// The Trigger trait.
pub trait Trigger {
    fn on_event<'event>(
        &mut self,
        event: EventRecord<'event>,
    ) -> Result<TriggerAction, TriggerError>;
    fn reset(&mut self);
}
