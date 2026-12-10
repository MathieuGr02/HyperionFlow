use std::time::Duration;

use crate::{config::KafkaConfiguration, error::KafkaError, position::KafkaPosition};
use hyperion_core::{
    components::event::{consumer::EventConsumer, error::EventError},
    message::encoded::EncodedMessage,
};
use rdkafka::{
    ClientConfig, Message,
    consumer::{BaseConsumer, CommitMode, Consumer},
};

#[derive(Debug)]
pub struct KafkaConsumer {
    config: KafkaConfiguration,
    client: BaseConsumer,
}

impl KafkaConsumer {
    pub fn connect(config: KafkaConfiguration) -> Result<Self, KafkaError> {
        let connection_string = format!("{}:{}", config.host, config.port);
        let client: BaseConsumer = ClientConfig::new()
            .set("bootstrap.servers", connection_string)
            .set("group.id", &config.group)
            .set("enable.auto.commit", "false")
            .set("enable.auto.offset.store", "false")
            .set("auto.offset.reset", "earliest")
            .create()
            .map_err(|e| KafkaError::ConsumerError(e.to_string()))?;

        client
            .subscribe(&[config.topic.as_str()])
            .map_err(|e| KafkaError::ConsumerError(e.to_string()))?;

        Ok(KafkaConsumer { client, config })
    }
}

impl EventConsumer for KafkaConsumer {
    fn fetch(&mut self) -> Result<Vec<EncodedMessage>, EventError> {
        let mut messages = Vec::new();

        loop {
            let message = match self.client.poll(Duration::ZERO) {
                Some(Ok(message)) => message,
                Some(Err(e)) => return Err(EventError::FetchError(e.to_string())),
                None => break,
            };

            let position = KafkaPosition {
                topic: message.topic().to_owned(),
                partition: message.partition(),
                offset: message.offset(),
            };

            let encoded_message = EncodedMessage::new(
                message.key().map(|key| key.to_vec()),
                message.payload().unwrap_or_default().to_vec(),
                position.into(),
            );

            self.client
                .store_offset(message.topic(), message.partition(), message.offset() + 1)
                .map_err(|e| KafkaError::ConsumerError(e.to_string()).into())?;

            messages.push(encoded_message);
        }

        Ok(messages)
    }

    fn commit(&mut self) -> Result<(), EventError> {
        self.client
            .commit_consumer_state(CommitMode::Sync)
            .map_err(|e| KafkaError::CommitError(e.to_string()).into())?;
        Ok(())
    }
}
