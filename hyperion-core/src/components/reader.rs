use crate::{
    components::{
        component::{Component, ComponentContext, DefaultComponentContext},
        receiver::Receiver,
        sender::Sender,
        store::{error::StoreError, reader::StoreReader},
    },
    message::{data::DataMessage, event::EventMessage},
};

pub struct ReaderComponent<RE, S, R, Ctx: ComponentContext = DefaultComponentContext> {
    reader: RE,
    sender: S,
    receiver: R,
    ctx: Ctx,
}

impl<RE, S, R> ReaderComponent<RE, S, R> {
    pub fn new(reader: RE, sender: S, receiver: R) -> Self {
        Self {
            reader,
            sender,
            receiver,
            ctx: DefaultComponentContext::default(),
        }
    }
}

impl<RE, S, R> Component for ReaderComponent<RE, S, R>
where
    RE: StoreReader,
    S: Sender<DataMessage>,
    R: Receiver<EventMessage>,
{
    type Output = ();
    type Error = StoreError;

    fn main_loop(&mut self) -> Result<Self::Output, Self::Error> {
        todo!()
    }
}
