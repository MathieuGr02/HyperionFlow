use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use thiserror::Error;
use tracing::{error, trace};

use crate::{
    components::{
        component::{
            Component, ComponentContext, ControlMessage, DataSourceComponent,
            DefaultComponentContext,
        },
        event::{consumer::EventConsumer, error::EventError},
        log::checkpoint::{Checkpoint, CheckpointError},
        receiver::Receiver,
        sender::Sender,
        store::{error::StoreError, writer::StoreWriter},
    },
    deserializer::{DeserializationError, Deserializer},
    message::{data::DataMessage, event::EventMessage},
};

/// The SourceComponent type.
///
/// Represents a component at the end of a graph, i.e. ... B <=> C ->, where C is the RC producing to an external system.
pub struct SourceComponent<T: Component, SS, SR, Ctx: ComponentContext = DefaultComponentContext> {
    pub component: T,
    // S/R to B
    source_receiver: SR,
    source_sender: SS,
    ctx: Ctx,
}

impl<T, SS, SR> SourceComponent<T, SS, SR>
where
    T: DataSourceComponent,
    SS: Sender<T::Output>,
    SR: Receiver<ControlMessage>,
{
    pub fn run(&mut self) -> Result<(), T::Error> {
        loop {
            if self.ctx.is_shutdown() {
                break;
            }

            // Fetching of records from external event source
            let res = self.component.fetch();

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

            let res = self.source_sender.send(batch);
            if let Err(e) = res {
                error!(error = %e, "Error sending");
            }

            let res = self.source_receiver.receive();
            match res {
                Ok(control) => {
                    self.component.on_control(control);
                }
                Err(e) => {
                    error!(error = %e, "Error receiving");
                }
            };

            /*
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
                if let Err(e) = self.sender.send(events) {
                    error!(error = %e, "Error while sending event message");
                }
            }
            */
        }

        Ok(())
    }
}

/*#[derive(Debug, Error)]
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
pub struct Source<C, W, D, S> {
    consumer: C,
    deserializer: D,
    writer: W,
    sender: S,
    checkpoint: Checkpoint,
}

impl<C, W, D, S> Source<C, W, D, S>
where
    C: EventConsumer,
    D: Deserializer,
    W: StoreWriter,
    S: EventSender,
{
    pub fn new(
        external: C,
        internal: W,
        deserializer: D,
        sender: S,
        checkpoint: Checkpoint,
    ) -> Result<Self, ()> {
        Ok(Source {
            consumer: external,
            writer: internal,
            deserializer: deserializer,
            sender,
            checkpoint,
        })
    }
}

impl<C, W, D, S> Component for Source<C, W, D, S>
where
    C: EventConsumer,
    D: Deserializer,
    W: StoreWriter,
    S: EventSender,
{
    type Output = ();
    type Error = SourceError;

    /// The main loop of the [Source] component.
    /// Here, data is continuously consumed from the external [EventConnector], which is then deserialized by the [Deserializer] and written to the data store of the [StoreWriter].
    ///
    /// Additionally, the latest written records are tracked via the [Checkpoint] such that in case of failure, the engine can restart and continue from the last processed set of records.
    fn main_loop(&mut self, shutdown: Arc<AtomicBool>) -> Result<Self::Output, Self::Error> {
        loop {

            }
        }

        Ok(())
    }
}*/
