use tracing::{error, trace};

use crate::{
    batch::Batch,
    components::{
        component::{Component, ComponentContext, DefaultComponentContext},
        receiver::Receiver,
        sender::Sender,
        store::{error::StoreError, writer::StoreWriter},
    },
    message::control_message::ControlMessage,
};

pub struct WriterComponent<W, S, R, Ctx: ComponentContext = DefaultComponentContext> {
    writer: W,
    sender: S,
    receiver: R,
    ctx: Ctx,
}

impl<W, S, R> WriterComponent<W, S, R> {
    pub fn new(writer: W, sender: S, receiver: R) -> Self {
        Self {
            writer,
            sender,
            receiver,
            ctx: DefaultComponentContext::default(),
        }
    }
}

impl<W, S, R> Component for WriterComponent<W, S, R>
where
    W: StoreWriter,
    S: Sender<ControlMessage>,
    R: Receiver<Batch>,
{
    type Output = ();
    type Error = StoreError;

    fn main_loop(&mut self) -> Result<Self::Output, Self::Error> {
        trace!("Starting");

        loop {
            if self.ctx.is_shutdown() {
                trace!("Shutting down");
                break;
            }

            let res = self.receiver.receive();
            let batch = match res {
                Ok(data) => data,
                Err(e) => {
                    error!(error = %e, "Error receiving");
                    continue;
                }
            };

            trace!("Received batch {}", batch.batch_id);

            let res = self.writer.write_batch(batch.data);
            match res {
                Ok(_) => self.sender.send(ControlMessage::ACK),
                Err(e) => {
                    error!(error = %e, "Error writing");
                    self.sender.send(ControlMessage::NACK)
                }
            };
        }

        Ok(())
    }
}
