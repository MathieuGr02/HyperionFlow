use hyperion_core::{
    components::trigger::{Trigger, TriggerAction, TriggerError},
    message::{
        event_record::EventRecord,
        process::{ProcessMessage, TimeRange},
    },
    validatable::{Validatable, ValidationError},
};
use hyperion_value::Timestamp;
use serde::Deserialize;
use tracing::trace;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case", tag = "type", content = "config")]
#[serde(deny_unknown_fields)]
pub enum TriggerType {
    CountTrigger(CountTrigger),
    TumbleWindowTrigger(WindowTrigger),
}

impl Validatable for TriggerType {
    fn validate(&self) -> Result<(), ValidationError> {
        match self {
            TriggerType::CountTrigger(count) => count.validate(),
            TriggerType::TumbleWindowTrigger(tumble) => tumble.validate(),
        }
    }
}

impl Trigger for TriggerType {
    type ActionType = TimeRange;

    fn on_event<'event>(
        &mut self,
        event: EventRecord<'event>,
    ) -> Result<TriggerAction<Self::ActionType>, TriggerError> {
        match self {
            TriggerType::CountTrigger(trigger) => trigger.on_event(event),
            TriggerType::TumbleWindowTrigger(trigger) => trigger.on_event(event),
        }
    }

    fn reset(&mut self) {
        match self {
            TriggerType::CountTrigger(trigger) => trigger.reset(),
            TriggerType::TumbleWindowTrigger(trigger) => trigger.reset(),
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct Window {
    pub lower: Timestamp,
    pub upper: Timestamp,
}

#[derive(Debug, Deserialize)]
pub struct WindowTrigger {
    pub size: i64,
    pub window: Option<Window>,
}

impl Validatable for WindowTrigger {
    fn validate(&self) -> Result<(), ValidationError> {
        if self.size <= 0 {
            return Err(ValidationError::InvalidValue {
                field: "size".to_string(),
                value: self.size.to_string(),
                reason: "Size > 0".to_string(),
            });
        }

        Ok(())
    }
}

impl Trigger for WindowTrigger {
    type ActionType = TimeRange;

    fn on_event<'event>(
        &mut self,
        event: EventRecord<'event>,
    ) -> Result<TriggerAction<Self::ActionType>, TriggerError> {
        if self.window.is_none() {
            // Bind beginning of window to lower timestamp.
            // TODO: Bind window to fixed timestamp starting point instead of first record
            let lower = event.ingestion_time.clone();
            let mut upper = lower.clone();
            upper.delay(self.size);
            self.window = Some(Window { lower, upper })
        }

        let window = self.window.as_ref().unwrap();

        if event.ingestion_time < &window.upper {
            Ok(TriggerAction::Continue)
        } else {
            let range = TimeRange {
                lower: window.lower,
                upper: window.upper,
            };

            Ok(TriggerAction::Fire(ProcessMessage { data: range }))
        }
    }

    fn reset(&mut self) {
        if let Some(window) = self.window.as_mut() {
            window.lower.delay(self.size);
            window.upper.delay(self.size);
        }
    }
}

/// The [CountTrigger] is a trigger which fires after `max` events have been observed
#[derive(Debug, Deserialize)]
pub struct CountTrigger {
    lower_timestamp: Option<Timestamp>,

    max: usize,
    #[serde(skip, default = "CountTrigger::default_counter")]
    counter: usize,
}

impl Validatable for CountTrigger {
    fn validate(&self) -> Result<(), ValidationError> {
        Ok(())
    }
}

impl CountTrigger {
    pub fn new(max: usize) -> Self {
        CountTrigger {
            lower_timestamp: None,
            counter: Self::default_counter(),
            max,
        }
    }

    pub fn default_counter() -> usize {
        0
    }
}

impl Trigger for CountTrigger {
    type ActionType = TimeRange;

    fn on_event<'event>(
        &mut self,
        event: EventRecord<'event>,
    ) -> Result<TriggerAction<Self::ActionType>, TriggerError> {
        if self.lower_timestamp.is_none() {
            self.lower_timestamp = Some(*event.ingestion_time);
        }

        self.counter += 1;

        if self.counter < self.max {
            return Ok(TriggerAction::Continue);
        }

        let range = TimeRange {
            lower: self.lower_timestamp.unwrap(),
            upper: *event.ingestion_time,
        };

        Ok(TriggerAction::Fire(ProcessMessage { data: range }))
    }

    fn reset(&mut self) {
        self.lower_timestamp = None;
        self.counter = 0;
    }
}
