use tracing::error;

use crate::components::{
    component::{Component, ComponentContext, ControlMessage, DefaultComponentContext},
    receiver::Receiver,
    sender::Sender,
    store::error,
};

/// The TaskComponent type.
///
/// Represents a component inside a graph, i.e. ... A <=> B <=> C ..., where B is the IC receiving data from A and sending data to C.
pub struct InternalComponent<
    T: Component,
    SS,
    SR,
    TS,
    TR,
    Ctx: ComponentContext = DefaultComponentContext,
> {
    pub component: T,

    // S/R to A
    source_sender: SS,
    source_receiver: SR,

    // S/R to C
    target_sender: TS,
    target_receiver: TR,
    ctx: Ctx,
}

impl<T, SS, SR, TS, TR, Ctx> InternalComponent<T, SS, SR, TS, TR, Ctx>
where
    T: Component,
    SS: Sender<ControlMessage>,
    SR: Receiver<T::Input>,
    TS: Sender<T::Output>,
    TR: Receiver<ControlMessage>,
    Ctx: ComponentContext,
{
    pub fn run(&mut self) -> Result<(), T::Error> {
        self.component.on_start()?;

        loop {
            if self.ctx.is_shutdown() {
                break;
            }

            let res = self.source_receiver.receive();
            let data = match res {
                Ok(data) => data,
                Err(e) => {
                    error!(error = %e, "Error receiving");
                    continue;
                }
            };

            let res = self.component.on_batch(data);
            let (data, control) = match res {
                Ok((data, control)) => (data, control),
                Err(e) => {
                    error!(error = %e, "Error calling component");
                    continue;
                }
            };

            let res = self.component.on_control(control);
            if let Err(e) = res {
                error!(error = %e, "Error on control");
                continue;
            }

            let res = self.target_sender.send(data);
            if let Err(e) = res {
                error!(error = %e, "Error sending");
                continue;
            }
        }

        self.component.on_stop()?;

        Ok(())
    }
}

/*#[derive(Debug, Error)]
pub enum TaskError {}

pub struct Task<ES, ER, P, T> {
    sender: ES,
    receiver: ER,
    processor: P,
    trigger: T,
    checkpoint: Checkpoint,
}

impl<ES, ER, P, T> Task<ES, ER, P, T>
where
    ER: EventReceiver,
    ES: EventSender,
    P: StoreProcessor<T::ActionType>,
    T: Trigger,
{
    pub fn new(
        processor: P,
        sender: ES,
        receiver: ER,
        trigger: T,
        checkpoint: Checkpoint,
    ) -> Result<Self, ()> {
        Ok(Task {
            processor,
            sender,
            receiver,
            trigger,
            checkpoint,
        })
    }
}

impl<ES, ER, P, T> Component for Task<ES, ER, P, T>
where
    ER: EventReceiver,
    ES: EventSender,
    P: StoreProcessor<T::ActionType>,
    T: Trigger,
{
    type Output = ();
    type Error = TaskError;

    fn main_loop(&mut self, shutdown: Arc<AtomicBool>) -> Result<Self::Output, Self::Error> {
        let span = span!(Level::TRACE, "task").entered();

        loop {
            if shutdown.load(Ordering::SeqCst) {
                info!("Shutting down");
                break;
            }

            let res = self.receiver.receive();
            let events = match res {
                Ok(events) => events,
                Err(e) => {
                    error!(error = %e, "Error receiving event messages");
                    break;
                }
            };

            for event in events {
                let res = self.trigger.on_event(event.as_event_record());
                if let Err(e) = res {
                    error!(error = %e, "Error during event handling");
                    continue;
                }

                let action = res.unwrap();

                if let TriggerAction::Fire(m) = action {
                    trace!("Calling operate {:?}", &m);
                    if let Err(e) = self.processor.process(m) {
                        error!(error = %e, "Error while executing task operation");
                    }

                    if let Err(e) = self.checkpoint.write_checkpoint(&event.position) {
                        error!(error = %e, "Error writing task checkpoint file");
                    }

                    self.trigger.reset();

                    if let Err(e) = self.sender.send(vec![event]) {
                        error!(error = %e, "Error while sending event message");
                    }
                }
            }
        }

        span.exit();
        Ok(())
    }
}*/
