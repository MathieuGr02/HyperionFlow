use std::sync::mpsc::{self, SyncSender};

use hyperion_core::{
    batch::Batch,
    components::comm::{
        duplex::{DuplexChannel, DuplexError},
        receiver::{Receiver, ReceiverError},
        sender::{Sender, SenderError},
    },
    message::{control_message::ControlMessage, event::EventMessage},
};

pub type BatchChannelSender = ChannelSender<Batch>;
pub type EventChannelSender = ChannelSender<Vec<EventMessage>>;
pub type ControlChannelSender = ChannelSender<ControlMessage>;

pub struct ChannelSender<T> {
    pub sender: SyncSender<T>,
}

pub struct Channel<T> {
    pub sender: ChannelSender<T>,
    pub receiver: ChannelReceiver<T>,
}

impl<T> Channel<T> {
    pub fn new(size: usize) -> Self {
        let (sender, receiver) = mpsc::sync_channel(size);
        let sender = ChannelSender { sender };
        let receiver = ChannelReceiver { receiver };
        Self { sender, receiver }
    }
}

impl<T> Sender<T> for ChannelSender<T> {
    fn send(&self, m: T) -> Result<(), SenderError> {
        self.sender
            .send(m)
            .map_err(|e| SenderError::Custom(e.to_string()))
    }
}

pub type BatchChannelReceiver = ChannelReceiver<Batch>;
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
        //self.receiver.try_iter().collect()
    }

    fn receive_all(&self) -> Result<Vec<T>, ReceiverError> {
        Ok(self.receiver.try_iter().collect())
    }

    fn flush(&mut self) {
        self.receive_all();
    }
}

pub struct DuplexSyncChannel<Send, Recv> {
    sender: ChannelSender<Send>,
    receiver: ChannelReceiver<Recv>,
}

impl<Send, Recv> DuplexSyncChannel<Send, Recv> {
    pub fn new_pair(size: usize) -> (DuplexSyncChannel<Send, Recv>, DuplexSyncChannel<Recv, Send>) {
        let Channel {
            sender: sender_1,
            receiver: receiver_1,
        } = Channel::new(size);
        let Channel {
            sender: sender_2,
            receiver: receiver_2,
        } = Channel::new(size);

        (
            DuplexSyncChannel {
                sender: sender_1,
                receiver: receiver_2,
            },
            DuplexSyncChannel {
                sender: sender_2,
                receiver: receiver_1,
            },
        )
    }
}

impl<Send, Recv> DuplexChannel<Send, Recv> for DuplexSyncChannel<Send, Recv> {
    fn send(&self, item: Send) -> Result<(), DuplexError> {
        self.sender
            .send(item)
            .map_err(|e| DuplexError::SenderError(e.to_string()))
    }

    fn send_all(&self, items: Vec<Send>) -> Result<(), DuplexError> {
        for item in items {
            self.send(item)?;
        }

        Ok(())
    }

    fn receive(&self) -> Result<Recv, DuplexError> {
        self.receiver
            .receive()
            .map_err(|e| DuplexError::ReceiverError(e.to_string()))
    }

    fn receive_all(&self) -> Result<Vec<Recv>, DuplexError> {
        self.receiver
            .receive_all()
            .map_err(|e| DuplexError::ReceiverError(e.to_string()))
    }

    fn flush_receiver(&self) -> Result<(), DuplexError> {
        self.receive_all()?;
        Ok(())
    }
}
