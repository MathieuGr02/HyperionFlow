use std::sync::mpsc::{Receiver, SyncSender};

use hyperion_core::components::{
    receiver::{Receiver, ReceiverError},
    sender::{Sender, SenderError},
};

pub struct EventChannelSender<T> {
    pub sender: SyncSender<Vec<T>>,
}

impl<T> Sender<T> for EventChannelSender<T> {
    fn send(&self, m: Vec<T>) -> Result<(), SenderError> {
        self.sender
            .send(m)
            .map_err(|e| SenderError::Custom(e.to_string()))
    }
}

pub struct EventChannelReceiver<T> {
    pub receiver: Receiver<Vec<T>>,
}

impl<T> Receiver<T> for EventChannelReceiver<T> {
    fn receive(&self) -> Result<Vec<T>, ReceiverError> {
        self.receiver
            .recv()
            .map_err(|e| ReceiverError::Custom(e.to_string()))
    }
}
