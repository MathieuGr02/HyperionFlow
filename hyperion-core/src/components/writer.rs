use tracing::{error, trace};

use crate::{
    batch::Batch,
    components::{
        comm::duplex::DuplexChannel,
        component::{Component, ComponentContext, DefaultComponentContext},
        store::{error::StoreError, writer::StoreWriter},
    },
    message::control_message::ControlMessage,
};

pub struct WriterComponent<W, C, Ctx: ComponentContext = DefaultComponentContext> {
    writer: W,
    channel: C,
    ctx: Ctx,
}

impl<W, C> WriterComponent<W, C> {
    pub fn new(writer: W, channel: C) -> Self {
        Self {
            writer,
            channel,
            ctx: DefaultComponentContext::default(),
        }
    }
}

impl<W, C> Component for WriterComponent<W, C>
where
    W: StoreWriter,
    C: DuplexChannel<ControlMessage, Batch>,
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

            let res = self.channel.receive();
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
                Ok(_) => self.channel.send(ControlMessage::ACK),
                Err(e) => {
                    error!(error = %e, "Error writing");
                    self.channel.send(ControlMessage::NACK)
                }
            };
        }

        Ok(())
    }
}
