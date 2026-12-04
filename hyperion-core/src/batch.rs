use std::fmt::Display;

use crate::message::data::DataMessage;

#[derive(Debug)]
pub struct BatchId(usize);

impl Display for BatchId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl BatchId {
    pub fn new(id: usize) -> Self {
        Self(id)
    }
}

#[derive(Debug)]
pub struct Batch {
    pub batch_id: BatchId,
    pub data: Vec<DataMessage>,
}
