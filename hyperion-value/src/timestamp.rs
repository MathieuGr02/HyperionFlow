use std::fmt::Display;

use serde::{Deserialize, Serialize};

use crate::value::Value;

#[derive(Debug, Deserialize, Serialize, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Timestamp {
    inner: i64,
}

impl Display for Timestamp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.inner)
    }
}

impl From<i64> for Timestamp {
    fn from(value: i64) -> Self {
        Timestamp { inner: value }
    }
}

impl Into<Value> for Timestamp {
    fn into(self) -> Value {
        Value::Timestamp(self)
    }
}

impl Timestamp {
    pub fn empty() -> Self {
        Timestamp { inner: 0 }
    }

    pub fn is_empty(&self) -> bool {
        self.inner == 0
    }

    pub fn now() -> Self {
        Timestamp {
            inner: time::OffsetDateTime::now_utc().unix_timestamp(),
        }
    }

    pub fn delay(&mut self, delay: i64) {
        self.inner += delay;
    }

    pub fn as_i64(self) -> i64 {
        self.inner
    }

    pub fn as_i64_ref(&self) -> &i64 {
        &self.inner
    }
}
