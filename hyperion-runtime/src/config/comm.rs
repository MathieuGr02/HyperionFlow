use std::sync::mpsc::SyncSender;

use hyperion_core::{
    components::{
        receiver::{Receiver, ReceiverError},
        sender::{Sender, SenderError},
    },
    message::{control_message::ControlMessage, event::EventMessage},
};

pub type EventChannelSender = ChannelSender<Vec<EventMessage>>;
pub type ControlChannelSender = ChannelSender<ControlMessage>;

pub struct ChannelSender<T> {
    pub sender: SyncSender<T>,
}

impl<T> Sender<T> for ChannelSender<T> {
    fn send(&self, m: T) -> Result<(), SenderError> {
        self.sender
            .send(m)
            .map_err(|e| SenderError::Custom(e.to_string()))
    }
}

pub type EventChannelReceiver = ChannelReceiver<Vec<EventMessage>>;
pub type ControlChannelReceiver = ChannelReceiver<ControlMessage>;

pub struct ChannelReceiver<T> {
    pub receiver: std::sync::mpsc::Receiver<T>,
}

impl<T> Receiver<T> for ChannelReceiver<T> {
    fn receive(&self) -> Result<T, ReceiverError> {
        self.receiver
            .recv()
            .map_err(|e| ReceiverError::Custom(e.to_string()))
    }
}
