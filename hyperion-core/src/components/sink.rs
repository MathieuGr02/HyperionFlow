use hyperion_value::Timestamp;
use thiserror::Error;
use tracing::{error, trace};

use crate::{
    components::{
        component::{Component, ComponentContext, DefaultComponentContext},
        log::checkpoint::Checkpoint,
        sender::Sender,
    },
    message::{control_message::ControlMessage, event::EventMessage},
    serializer::Serializer,
};
use crate::{
    components::{event::producer::EventProducer, receiver::Receiver, store::reader::StoreReader},
    message::read::ReadMessage,
};

#[derive(Debug, Error)]
pub enum SinkError {}

pub struct Sink<SS, SR, R, S, EP, Ctx: ComponentContext = DefaultComponentContext>
where
    SS: Sender<ControlMessage>,
    SR: Receiver<Vec<EventMessage>>,
    R: StoreReader,
    S: Serializer,
    EP: EventProducer,
{
    sender: SS,
    receiver: SR,
    reader: R,
    serializer: S,
    producer: EP,
    checkpoint: Checkpoint,
    ctx: Ctx,
}

impl<SS, SR, R, S, EP> Sink<SS, SR, R, S, EP>
where
    SS: Sender<ControlMessage>,
    SR: Receiver<Vec<EventMessage>>,
    R: StoreReader,
    S: Serializer,
    EP: EventProducer,
{
    pub fn new(
        sender: SS,
        receiver: SR,
        reader: R,
        serializer: S,
        producer: EP,
        checkpoint: Checkpoint,
    ) -> Result<Self, ()> {
        Ok(Sink {
            sender,
            receiver,
            reader,
            serializer,
            producer,
            checkpoint,
            ctx: DefaultComponentContext::default(),
        })
    }
}

impl<SS, SR, R, S, EP> Component for Sink<SS, SR, R, S, EP>
where
    SS: Sender<ControlMessage>,
    SR: Receiver<Vec<EventMessage>>,
    R: StoreReader,
    S: Serializer,
    EP: EventProducer,
{
    type Output = ();

    type Error = SinkError;

    /// Loop has the following flow structure:
    /// Receive all event messages
    ///       |
    ///       V
    /// Next iteration
    fn main_loop(&mut self) -> Result<Self::Output, Self::Error> {
        trace!("Starting");

        let mut latest = Timestamp::empty();

        loop {
            if self.ctx.is_shutdown() {
                trace!("Shutting down");
                break;
            }

            let res = self.receiver.receive();
            let events = match res {
                Ok(events) => events,
                Err(e) => {
                    error!(error = %e, "Error receiving event messages");
                    if let Err(e) = self.sender.send(ControlMessage::NACK) {
                        error!(error = %e, "Error sending control message");
                        break;
                    }
                    continue;
                }
            };

            if let Some(event) = events.last() {
                if let Err(e) = self.checkpoint.stage_checkpoint(&event.position) {
                    error!(error = %e, "Error staging checkpoint file");
                }
            }

            let m = ReadMessage {
                time: latest.clone(),
            };
            let res = self.reader.read(m);
            let data = match res {
                Ok(data) => data,
                Err(e) => {
                    error!(error = %e, "Read error");
                    continue;
                }
            };

            if let Err(e) = self.checkpoint.write_checkpoint() {
                error!(error = %e, "Error writing checkpoint file");
            }

            if data.is_empty() {
                trace!("No data");
                continue;
            }

            latest = data.last().unwrap().time;

            let ser: Vec<Vec<_>> = data
                .into_iter()
                .map(|d| self.serializer.serialize(d.value).unwrap())
                .collect();

            trace!("Pushing {} records", ser.len());
            if let Err(e) = self.producer.push(ser) {
                error!(error = %e, "Error pushing data to external source");
            }

            let res = self.sender.send(ControlMessage::ACK);
            if let Err(e) = res {
                error!(error = %e, "Error sending control message");
            }

            //self.producer.commit();
        }

        Ok(())
    }
}
