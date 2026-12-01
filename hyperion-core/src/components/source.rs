use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use thiserror::Error;
use tracing::{error, trace};

use crate::{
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
pub struct Source<C, W, D, TS, TR, Ctx: ComponentContext = DefaultComponentContext> {
    consumer: C,
    deserializer: D,
    writer: W,
    target_sender: TS,
    target_receiver: TR,
    checkpoint: Checkpoint,
    ctx: Ctx,
}

impl<C, W, D, TS, TR> Source<C, W, D, TS, TR>
where
    C: EventConsumer,
    D: Deserializer,
    W: StoreWriter,
    TS: Sender<Vec<EventMessage>>,
    TR: Receiver<ControlMessage>,
{
    pub fn new(
        external: C,
        internal: W,
        deserializer: D,
        sender: TS,
        receiver: TR,
        checkpoint: Checkpoint,
    ) -> Result<Self, ()> {
        Ok(Source {
            consumer: external,
            writer: internal,
            deserializer: deserializer,
            target_sender: sender,
            target_receiver: receiver,
            checkpoint,
            ctx: DefaultComponentContext::default(),
        })
    }
}

impl<C, W, D, TS, TR> Component for Source<C, W, D, TS, TR>
where
    C: EventConsumer,
    D: Deserializer,
    W: StoreWriter,
    TS: Sender<Vec<EventMessage>>,
    TR: Receiver<ControlMessage>,
{
    type Output = ();
    type Error = SourceError;

    /// The main loop of the [Source] component.
    /// Here, data is continuously consumed from the external [EventConnector], which is then deserialized by the [Deserializer] and written to the data store of the [StoreWriter].
    ///
    /// Additionally, the latest written records are tracked via the [Checkpoint] such that in case of failure, the engine can restart and continue from the last processed set of records.
    fn main_loop(&mut self) -> Result<Self::Output, Self::Error> {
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

            if !data.is_empty() {
                // Write checkpoint for latest record from external event source
                if let Some(last) = events.last() {
                    if let Err(e) = self.checkpoint.write_checkpoint(&last.position) {
                        error!(error = %e, "Error writing checkpoint file");
                    }
                }

                // Write records to internal data store
                if let Err(e) = self.writer.write_batch(data) {
                    error!(error = %e, "Store write error");
                }

                // Commit records for external event source
                if let Err(e) = self.consumer.commit() {
                    error!(error = %e, "Event commit error");
                }

                // Send event messages to next component
                if let Err(e) = self.target_sender.send(events) {
                    error!(error = %e, "Error while sending event message");
                }
            }

            let res = self.target_receiver.receive();
            match res {
                Ok(m) => match m {
                    ControlMessage::ACK => todo!(),
                    ControlMessage::NACK => todo!(),
                },
                Err(e) => {
                    error!(error = %e, "Error receiving control message");
                }
            }
        }

        Ok(())
    }
}
