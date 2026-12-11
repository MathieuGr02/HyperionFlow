use thiserror::Error;

#[derive(Debug, Error)]
pub enum ReceiverError {
    #[error("{0}")]
    Custom(String),
}

pub trait Receiver<T> {
    fn receive(&self) -> Result<T, ReceiverError>;
    fn receive_all(&self) -> Result<Vec<T>, ReceiverError>;
    fn flush(&mut self);
}
