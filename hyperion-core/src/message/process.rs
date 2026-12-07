use std::fmt::Debug;

use hyperion_value::Timestamp;

/// The process message.
/// Provides the relevant information for the processing step to the underlying data store.
#[derive(Debug)]
pub struct ProcessMessage {
    pub data: TimeRange,
    pub operation: Operation,
}

#[derive(Debug)]
pub enum Operation {
    Range,
    Window,
}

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
