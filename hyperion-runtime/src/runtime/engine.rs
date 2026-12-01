use std::{fs, process::exit, sync::mpsc};

use hyperion_core::{
    components::{sink::SinkError, source::SourceError, task::TaskError},
    validatable::{Validatable, ValidationError},
};
use hyperion_lang::ast::{ASTError, LogicalPlan};
use thiserror::Error;
use tracing::{debug, error};

use crate::{
    config::{
        comm::{ChannelReceiver, ChannelSender},
        engine::EngineConfig,
        pipeline::PipelineConfig,
    },
    runtime::{
        runtime_compiler::RuntimeCompiler,
        runtime_visitor::RuntimeVisitor,
        thread_manager::{ThreadManager, ThreadManagerError},
    },
};

/// The [Engine] type if the main runner of the manager.
///
/// It handles the setup of the different components of the pipeline as well as their lifecycle
///
/// It holds all the thread configurations or their running counterpart
pub struct Engine {
    config: EngineConfig,
    manager: ThreadManager<Result<(), EngineError>>,
}

#[derive(Debug, Error)]
pub enum EngineError {
    #[error("Invalid config: {0}")]
    InvalidConfig(#[from] ValidationError),
    #[error("Source error: {0}")]
    SourceError(#[from] SourceError),
    #[error("Task error: {0}")]
    TaskError(#[from] TaskError),
    #[error("Sink error: {0}")]
    SinkError(#[from] SinkError),
    #[error("Connection error: {0}")]
    ConnectionError(String),
    #[error("Thread manager error: {0}")]
    ThreadManagerError(#[from] ThreadManagerError),
    #[error("Query error: {0}")]
    ASTError(#[from] ASTError),
    #[error("{0}")]
    Custom(String),
}

impl Engine {
    /// Initialise the engine with its default configuration
    pub fn init() -> Self {
        let config = EngineConfig::default();

        let exists = fs::exists(&config.config_path);
        if matches!(exists, Ok(false)) || exists.is_err() {
            if let Err(e) = fs::create_dir(&config.config_path) {
                panic!("{}", &e.to_string());
            }
        }

        let exists = fs::exists(&config.checkpoint_path);
        if matches!(exists, Ok(false)) || exists.is_err() {
            if let Err(e) = fs::create_dir(&config.checkpoint_path) {
                panic!("{}", &e.to_string());
            }
        }

        Engine {
            manager: ThreadManager::default(),
            config,
        }
    }

    fn build_channel<T>(bound: usize) -> (ChannelSender<T>, ChannelReceiver<T>) {
        let (sender, receiver) = mpsc::sync_channel(bound);
        (ChannelSender { sender }, ChannelReceiver { receiver })
    }

    pub fn setup_pipeline(&mut self, config: PipelineConfig) -> Result<(), EngineError> {
        debug!("Validating pipeline configuration: {}", config.name);

        config.validate()?;

        debug!("Building pipeline configuration: {}", config.name);

        let (source_event_sender, task_event_receiver) =
            Self::build_channel(self.config.channel_size);

        let (task_control_sender, source_control_receiver) =
            Self::build_channel(self.config.channel_size);

        let (sink_control_sender, task_control_receiver) =
            Self::build_channel(self.config.channel_size);

        let (task_event_sender, sink_event_receiver) =
            Self::build_channel(self.config.channel_size);

        debug!("Building source configuration: {}", config.source.name);

        let (source_name, source) = config.source.build(
            &self.config.checkpoint_path,
            source_event_sender,
            source_control_receiver,
        )?;

        debug!("Building task configuration: {}", config.task.name);

        let mut plan = LogicalPlan::parse(&config.task.processor.query)
            .map_err(|e| EngineError::Custom(e.to_string()))?;

        let res = plan.accept_mut(&mut RuntimeVisitor {
            default_time_column: String::from("_ingestion_time"),
        });

        let runtime = plan.fold(&mut RuntimeCompiler)?;

        if let Err(e) = res {
            error!(error = %e, "Unable to mutate logical plan");
            exit(1);
        }

        let (task_name, task) = config.task.build(
            &self.config.checkpoint_path,
            task_control_receiver,
            task_control_sender,
            task_event_receiver,
            task_event_sender,
            runtime.trigger_type.unwrap(),
            &plan,
        )?;

        debug!("Building sink configuration: {}", config.sink.name);

        let (sink_name, sink) = config.sink.build(
            &self.config.checkpoint_path,
            sink_event_receiver,
            sink_control_sender,
        )?;

        debug!("Adding pipeline configurations to thread manager");

        self.manager.add_configs(vec![
            (source_name.clone(), source.into()),
            (task_name.clone(), task.into()),
            (sink_name.clone(), sink.into()),
        ])?;

        debug!("Starting pipeline threads");

        self.manager.start_threads(&[
            source_name.as_str(),
            task_name.as_str(),
            sink_name.as_str(),
        ])?;

        Ok(())
    }
}
