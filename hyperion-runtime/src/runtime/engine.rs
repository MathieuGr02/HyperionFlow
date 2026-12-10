use std::{fs, path::PathBuf, process::exit};

use hyperion_core::{
    components::{sink::SinkError, source::SourceError, store::error::StoreError, task::TaskError},
    validatable::{Validatable, ValidationError},
};
use hyperion_lang::{algebra_ast::LogicalPlan, error::ASTError, pipeline::PipelineAST};
use thiserror::Error;
use tracing::{debug, error, trace};

use crate::{
    config::{comm::Channel, engine::EngineConfig, pipeline::PipelineConfig},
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

pub struct BuildContext<'build> {
    pub checkpoint_path: &'build PathBuf,
    pub logical_plan: &'build LogicalPlan,
}

#[derive(Debug, Error)]
pub enum EngineError {
    #[error("Store error: {0}")]
    StoreError(#[from] StoreError),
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

    pub fn setup_pipeline(&mut self, config: PipelineConfig) -> Result<(), EngineError> {
        debug!("Validating pipeline configuration: {}", config.name);

        config.validate()?;

        debug!("Building pipeline configuration: {}", config.name);

        let Channel {
            sender: source_event_sender,
            receiver: task_event_receiver,
        } = Channel::new(self.config.channel_size);

        let Channel {
            sender: task_control_sender,
            receiver: source_control_receiver,
        } = Channel::new(self.config.channel_size);

        let Channel {
            sender: sink_control_sender,
            receiver: task_control_receiver,
        } = Channel::new(self.config.channel_size);

        let Channel {
            sender: task_event_sender,
            receiver: sink_event_receiver,
        } = Channel::new(self.config.channel_size);

        let Channel {
            sender: writer_batch_sender,
            receiver: writer_batch_receiver,
        } = Channel::new(self.config.channel_size);
        let Channel {
            sender: writer_control_sender,
            receiver: writer_control_receiver,
        } = Channel::new(self.config.channel_size);

        trace!("Parsing task query into logical plan");
        let mut pipeline = PipelineAST::parse(&config.task.processor.query)
            .map_err(|e| EngineError::Custom(e.to_string()))?;

        let mut plan = pipeline.plan();

        trace!("Processing logical plan");
        let res = plan.accept_mut(&mut RuntimeVisitor::default());
        if let Err(e) = res {
            error!(error = %e, "Unable to mutate logical plan");
            exit(1);
        }

        trace!("Compiling logical plan into runtime plan");
        let runtime = plan.fold(&mut RuntimeCompiler)?;

        let build_context = BuildContext {
            checkpoint_path: &self.config.checkpoint_path,
            logical_plan: &plan,
        };

        debug!("Building source configuration: {}", config.source.name);

        let mut runnables = Vec::new();

        let sources = config.source.build(
            &build_context,
            writer_batch_sender,
            writer_batch_receiver,
            writer_control_sender,
            writer_control_receiver,
            source_event_sender,
            source_control_receiver,
        )?;
        runnables.extend(sources);

        debug!("Building task configuration: {}", config.task.name);

        let tasks = config.task.build(
            &build_context,
            task_control_receiver,
            task_control_sender,
            task_event_receiver,
            task_event_sender,
            runtime.trigger_type.unwrap(),
        )?;
        runnables.extend(tasks);

        debug!("Building sink configuration: {}", config.sink.name);

        let sinks = config
            .sink
            .build(&build_context, sink_event_receiver, sink_control_sender)?;
        runnables.extend(sinks);

        debug!("Adding pipeline configurations to thread manager");

        let runnable_names: Vec<String> = runnables.iter().map(|x| x.0.clone()).collect();

        self.manager.add_configs(runnables)?;

        let names: Vec<&str> = runnable_names.iter().map(|s| s.as_str()).collect();

        debug!("Starting pipeline threads");

        self.manager.start_threads(&names)?;

        Ok(())
    }
}
