use std::fmt::Debug;

use hyperion_value::Timestamp;

/// The process message.
/// Provides the relevant information for the processing step to the underlying data store.
#[derive(Debug)]
pub struct ProcessMessage<T: MessageType> {
    pub data: T,
}

pub trait MessageType: Debug {}

/// The Range MessageType.
/// Defines a time range.
#[derive(Debug)]
pub struct TimeRange {
    pub lower: Timestamp,
    pub upper: Timestamp,
}

impl TimeRange {
    pub fn lower(&self) -> &Timestamp {
        &self.lower
    }

    pub fn upper(&self) -> &Timestamp {
        &self.upper
    }
}

impl MessageType for TimeRange {}

#[derive(Debug)]
pub struct TumblingWindow {}
