use thiserror::Error;
use tracing::{error, info, trace, warn};

use crate::{
    batch::{Batch, BatchId},
    components::{
        component::{Component, ComponentContext, DefaultComponentContext},
        event::{consumer::EventConsumer, error::EventError},
        log::checkpoint::{Checkpoint, CheckpointError},
        receiver::Receiver,
        sender::Sender,
        store::{error::StoreError, writer::StoreWriter},
    },
    deserializer::{DeserializationError, Deserializer},
    message::{control_message::ControlMessage, data::DataMessage, event::EventMessage},
};

#[derive(Debug, Error)]
pub enum SourceError {
    #[error("Fetch error: {0}")]
    FetchError(#[source] EventError),
    #[error("Deserialization error: {0}")]
    DeserializationError(#[from] DeserializationError),
    #[error("Checkpoint error: {0}")]
    CheckpointError(#[from] CheckpointError),
    #[error("Write error: {0}")]
    WriteError(#[from] StoreError),
    #[error("Commit error: {0}")]
    CommitError(#[source] EventError),
}

/// The [Source] is a generic construct acting as the entry point of data from an external event source into the engine.
#[derive(Debug)]
pub struct Source<C, D, WS, TS, R, Ctx: ComponentContext = DefaultComponentContext> {
    consumer: C,
    deserializer: D,
    writer_sender: WS,
    writer_receiver: R,
    target_sender: TS,
    target_receiver: R,
    checkpoint: Checkpoint,
    ctx: Ctx,
}

impl<C, D, WS, TS, R> Source<C, D, WS, TS, R>
where
    C: EventConsumer,
    D: Deserializer,
    WS: Sender<Batch>,
    TS: Sender<Vec<EventMessage>>,
    R: Receiver<ControlMessage>,
{
    pub fn new(
        external: C,
        deserializer: D,
        writer_sender: WS,
        writer_receiver: R,
        target_sender: TS,
        target_receiver: R,
        checkpoint: Checkpoint,
    ) -> Result<Self, ()> {
        Ok(Source {
            consumer: external,
            writer_sender,
            writer_receiver,
            target_sender,
            target_receiver,
            deserializer,
            checkpoint,
            ctx: DefaultComponentContext::default(),
        })
    }
}

impl<C, D, WS, TS, R> Component for Source<C, D, WS, TS, R>
where
    C: EventConsumer,
    D: Deserializer,
    WS: Sender<Batch>,
    TS: Sender<Vec<EventMessage>>,
    R: Receiver<ControlMessage>,
{
    type Output = ();
    type Error = SourceError;

    /// The main loop of the [Source] component.
    /// Here, data is continuously consumed from the external [EventConnector], which is then deserialized by the [Deserializer] and written to the data store of the [StoreWriter].
    ///
    /// Additionally, the latest written records are tracked via the [Checkpoint] such that in case of failure, the engine can restart and continue from the last processed set of records.
    ///
    /// Loop has the following flow structure:
    /// Fetch records
    ///       |
    ///       V
    /// Deserialize records
    ///       |
    ///       V
    /// Send to Writer
    ///       |
    ///       V
    /// Wait on writer control message -> NACK
    ///      |
    ///     ACK
    ///      |
    ///      V
    /// Write checkpoint
    /// Send event message to target
    ///      |
    ///      V
    /// Wait on target control message -> NACK
    ///      |
    ///     ACK
    ///      |
    ///      V
    /// Next iteration
    fn main_loop(&mut self) -> Result<Self::Output, Self::Error> {
        info!("Starting");

        loop {
            // Shutdown hook controlled by external system through atomic boolean
            if self.ctx.is_shutdown() {
                trace!("Shutting down");
                break;
            }

            // Fetching of records from external event source
            let res = self.consumer.fetch();

            let batch = match res {
                Ok(data) => data,
                Err(e) => {
                    error!(error = %e, "Error fetching data from external source");
                    continue;
                }
            };

            if batch.is_empty() {
                continue;
            }

            trace!("Fetched {} items", batch.len());

            let (batch, errors): (Vec<_>, Vec<_>) = batch
                .into_iter()
                .map(|item| {
                    trace!("Decoding message position {:?}", &item.position);
                    item.decode(&self.deserializer)
                })
                .partition(Result::is_ok);

            let errors: Vec<DeserializationError> =
                errors.into_iter().map(Result::unwrap_err).collect();
            if !errors.is_empty() {
                error!("{:?}", errors);
                continue;
            }

            let (data, events): (Vec<DataMessage>, Vec<EventMessage>) = batch
                .into_iter()
                .map(Result::unwrap)
                .map(|m| m.split())
                .collect();

            if data.is_empty() {
                warn!("Empty data");
            }

            // Prepare the checkpoint
            if let Some(last) = events.last()
                && let Err(e) = self.checkpoint.stage_checkpoint(&last.position)
            {
                error!(error = %e, "Error writing checkpoint file");
            }

            let batch = Batch {
                batch_id: BatchId::new(1),
                data,
            };

            trace!("Sending batch {} to writer", batch.batch_id);
            if let Err(e) = self.writer_sender.send(batch) {
                error!(error = %e, "Error sending batch to writer");
            }
            trace!("Finished sending batch to writer");

            trace!("Receiving control message from writer");
            let res = self.writer_receiver.receive();
            trace!("Received control message from writer");
            match res {
                // Write successful.
                // Can commit the offset of the consumer and write persistent checkpoint
                Ok(ControlMessage::ACK) => {
                    // Commit records for external event source
                    if let Err(e) = self.consumer.commit() {
                        error!(error = %e, "Event commit error");
                    }

                    // Write checkpoint for latest record from external event source
                    if let Err(e) = self.checkpoint.write_checkpoint() {
                        error!(error = %e, "Error writing checkpoint file");
                    }

                    // Send event messages to next component
                    trace!("Sending event message to target");
                    if let Err(e) = self.target_sender.send(events) {
                        error!(error = %e, "Error while sending event message");
                    }
                    trace!("Finished sending event message to target");

                    match self.target_receiver.receive() {
                        _ => (),
                    };
                }
                // Write not successful.
                //
                Ok(ControlMessage::NACK) => {}
                Err(e) => {
                    error!(error = %e, "Error receiving")
                }
            }
        }

        Ok(())
    }
}
