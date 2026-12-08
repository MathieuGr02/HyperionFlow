use std::path::PathBuf;

use hyperion_core::{
    components::log::checkpoint::Checkpoint, schema::Schema, validatable::Validatable,
};
use serde::Deserialize;

#[cfg(feature = "sql")]
use crate::runtime::writer::RuntimeWriter;
use crate::{
    config::{
        comm::{
            BatchChannelReceiver, BatchChannelSender, ControlChannelReceiver, ControlChannelSender,
            EventChannelSender,
        },
        consumer::{Consumer, ConsumerConfig},
        deserializer::DeserializerType,
        writer::{Writer, WriterConfig},
    },
    runtime::{
        engine::{BuildContext, EngineError},
        runnable::{Runnable, ToRunnable},
        source::RuntimeSource,
    },
};

#[cfg(feature = "cypher")]
use hyperion_cypher::writer::Neo4jWriter;
#[cfg(feature = "kafka")]
use hyperion_kafka::consumer::KafkaConsumer;
#[cfg(feature = "mql")]
use hyperion_mql::writer::MongoDBWriter;
#[cfg(feature = "sql")]
use hyperion_sql::stores::postgres::writer::PostgreSQLWriter;

#[derive(Debug, Deserialize)]
pub struct SourceConfig {
    pub name: String,
    #[serde(deserialize_with = "Schema::deserialize_schema")]
    pub schema: Schema,
    pub consumer: ConsumerConfig,
    pub writer: WriterConfig,
    pub deserializer: DeserializerType,
}

impl Validatable for SourceConfig {
    fn validate(&self) -> Result<(), hyperion_core::validatable::ValidationError> {
        self.consumer.validate()?;
        self.writer.validate()?;
        Ok(())
    }
}

impl SourceConfig {
    fn build_external(config: ConsumerConfig) -> Result<Consumer, EngineError> {
        let external: Consumer = match config {
            #[cfg(feature = "kafka")]
            ConsumerConfig::Kafka(kafka) => Consumer::Kafka(
                KafkaConsumer::connect(kafka)
                    .map_err(|e| EngineError::ConnectionError(e.to_string()))?,
            ),
        };

        Ok(external)
    }

    fn build_writer(
        config: WriterConfig,
        receiver: BatchChannelReceiver,
        sender: ControlChannelSender,
        build_context: &BuildContext<'_>,
    ) -> Result<Writer, EngineError> {
        let writer = match config {
            #[cfg(feature = "sql")]
            WriterConfig::Postgres(config) => {
                let writer = PostgreSQLWriter::connect(config, &build_context.schema)
                    .map_err(|e| EngineError::ConnectionError(e.to_string()))?;
                Writer::Postgres(RuntimeWriter::new(writer, sender, receiver))
            }
            #[cfg(feature = "mql")]
            WriterConfig::Mongodb(config) => {
                let writer = MongoDBWriter::connect(config, &build_context.schema)
                    .map_err(|e| EngineError::ConnectionError(e.to_string()))?;
                Writer::Mongodb(RuntimeWriter::new(writer, sender, receiver))
            }
            #[cfg(feature = "cypher")]
            WriterConfig::Neo4j(config) => {
                let writer = Neo4jWriter::connect(config, &build_context.schema)
                    .map_err(|e| EngineError::ConnectionError(e.to_string()))?;
                Writer::Neo4j(RuntimeWriter::new(writer, sender, receiver))
            }
        };

        Ok(writer)
    }

    pub fn build(
        self,
        build_context: &BuildContext<'_>,
        writer_batch_sender: BatchChannelSender,
        writer_batch_receiver: BatchChannelReceiver,
        writer_control_sender: ControlChannelSender,
        writer_control_receiver: ControlChannelReceiver,
        target_sender: EventChannelSender,
        target_receiver: ControlChannelReceiver,
    ) -> Result<Vec<(String, Box<dyn Runnable<Output = Result<(), EngineError>>>)>, EngineError>
    {
        let external = Self::build_external(self.consumer)?;
        let internal = Self::build_writer(
            self.writer,
            writer_batch_receiver,
            writer_control_sender,
            build_context,
        )?
        .to_runnable();

        let checkpoint = Checkpoint::new(build_context.checkpoint_path, self.name.clone());
        let source = RuntimeSource::new(
            external,
            self.deserializer,
            writer_batch_sender,
            writer_control_receiver,
            target_sender,
            target_receiver,
            checkpoint,
        )
        .map_err(|_| EngineError::ConnectionError("Error building runtime source".to_string()))?;

        let writer = (format!("{}_WRITER", self.name), internal);
        let source = (self.name, source.to_runnable());
        Ok(vec![source, writer])
    }
}
