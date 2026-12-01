use thiserror::Error;

use crate::message::event::EventMessage;

#[derive(Debug, Error)]
pub enum ReceiverError {
    #[error("{0}")]
    Custom(String),
}

pub trait Receiver<T> {
    fn receive(&self) -> Result<T, ReceiverError>;
}
