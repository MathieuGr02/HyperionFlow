use std::path::PathBuf;

use hyperion_core::{
    components::log::checkpoint::Checkpoint,
    validatable::{Validatable, ValidationError},
};
use hyperion_lang::ast::LogicalPlan;
use serde::Deserialize;

use crate::{
    config::{
        comm::{
            ControlChannelReceiver, ControlChannelSender, EventChannelReceiver, EventChannelSender,
        },
        processor::{Processor, ProcessorConfig, ProcessorConfigType},
        trigger::TriggerType,
    },
    runtime::{
        engine::{BuildContext, EngineError},
        runnable::{Runnable, ToRunnable},
        task::RuntimeTask,
    },
};

#[cfg(feature = "cypher")]
use hyperion_cypher::processor::Neo4jProcessor;
#[cfg(feature = "mql")]
use hyperion_mql::processor::MongoDBProcessor;
#[cfg(feature = "sql")]
use hyperion_sql::stores::postgres::processor::PostgreSQLProcessor;

#[derive(Debug, Deserialize)]
pub struct TaskConfig {
    pub name: String,
    pub processor: ProcessorConfig,
}

impl Validatable for TaskConfig {
    fn validate(&self) -> Result<(), ValidationError> {
        Self::field_string_empty("name", &self.name)?;
        self.processor.validate()?;
        Ok(())
    }
}

impl TaskConfig {
    pub fn build(
        self,
        build_context: &BuildContext<'_>,
        control_receiver: ControlChannelReceiver,
        control_sender: ControlChannelSender,
        event_receiver: EventChannelReceiver,
        event_sender: EventChannelSender,
        trigger: TriggerType,
    ) -> Result<Vec<(String, Box<dyn Runnable<Output = Result<(), EngineError>>>)>, EngineError>
    {
        let operator = match self.processor.config_type {
            #[cfg(feature = "sql")]
            ProcessorConfigType::Postgres(config) => Processor::Postgres(
                PostgreSQLProcessor::connect(
                    config,
                    build_context.logical_plan,
                    &build_context.schema,
                )
                .map_err(|e| EngineError::ConnectionError(e.to_string()))?,
            ),
            #[cfg(feature = "mql")]
            ProcessorConfigType::Mongodb(config) => Processor::Mongodb(
                MongoDBProcessor::connect(
                    config,
                    build_context.logical_plan,
                    &build_context.schema,
                )
                .map_err(|e| EngineError::ConnectionError(e.to_string()))?,
            ),
            #[cfg(feature = "cypher")]
            ProcessorConfigType::Neo4j(config) => Processor::Neo4j(
                Neo4jProcessor::connect(config, build_context.logical_plan, &build_context.schema)
                    .map_err(|e| EngineError::ConnectionError(e.to_string()))?,
            ),
        };
        let checkpoint = Checkpoint::new(build_context.checkpoint_path, self.name.clone());
        let task = RuntimeTask::new(
            operator,
            control_receiver,
            event_sender,
            event_receiver,
            control_sender,
            trigger,
            checkpoint,
        )
        .map_err(|_| EngineError::ConnectionError("Error building runtime task".to_string()))?;

        let task = (self.name, task.to_runnable());
        Ok(vec![task])
    }
}
