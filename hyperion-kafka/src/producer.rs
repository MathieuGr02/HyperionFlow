use std::time::Duration;

use hyperion_core::components::event::{error::EventError, producer::EventProducer};

use rdkafka::{
    config::ClientConfig,
    producer::{BaseProducer, BaseRecord, Producer},
};

use tracing::trace;

use crate::{config::KafkaConfiguration, error::KafkaError};

pub struct KafkaProducer {
    config: KafkaConfiguration,
    client: BaseProducer,
}

impl KafkaProducer {
    pub fn connect(config: KafkaConfiguration) -> Result<Self, KafkaError> {
        let bootstrap_servers = format!("{}:{}", config.host, config.port);

        let client: BaseProducer = ClientConfig::new()
            .set("bootstrap.servers", bootstrap_servers)
            .set("acks", "1")
            .set("message.timeout.ms", "1000")
            .create()
            .map_err(|e| KafkaError::ConnectionError {
                host: config.host.clone(),
                port: config.port,
                error: e,
            })?;

        Ok(Self { config, client })
    }
}

impl EventProducer for KafkaProducer {
    fn push(&mut self, items: Vec<Vec<u8>>) -> Result<(), EventError> {
        trace!("Sending {} records", items.len());

        for item in items {
            let record = BaseRecord::<'_, (), Vec<u8>>::to(&self.config.topic).payload(&item);

            self.client
                .send(record)
                .map_err(|(e, _)| KafkaError::SendError(e).into())?;
        }

        self.client
            .flush(Duration::from_secs(10))
            .map_err(|e| KafkaError::SendError(e).into())?;

        Ok(())
    }

    fn commit(&mut self) -> Result<(), EventError> {
        self.client
            .flush(Duration::from_secs(10))
            .map_err(|e| KafkaError::SendError(e).into())?;

        Ok(())
    }
}
