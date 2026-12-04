use rdkafka::config::{ClientConfig, RDKafkaLogLevel};
use rdkafka::consumer::stream_consumer::StreamConsumer;
use rdkafka::consumer::{Consumer, DefaultConsumerContext};
use tracing::info;

use crate::auth::KafkaAuth;
use crate::config::AppConfig;

pub async fn init_consumer(config: &AppConfig, auth: KafkaAuth) -> StreamConsumer {
    let context = DefaultConsumerContext;
    info!("Brokers: {}", config.kafka.brokers);
    info!("Group ID: {}", config.kafka.in_group_id);
    let consumer: StreamConsumer<DefaultConsumerContext> = auth
        .apply(
            ClientConfig::new()
                .set("bootstrap.servers", config.kafka.brokers.clone())
                .set("group.id", config.kafka.in_group_id.clone())
                .set("enable.partition.eof", "false")
                .set("session.timeout.ms", "6000")
                .set("enable.auto.commit", "true"),
        )
        .set_log_level(RDKafkaLogLevel::Debug)
        .create_with_context(context)
        .expect("Consumer creation error");

    let topics: Vec<&str> = config.kafka.in_topics.split(',').collect();
    info!("Subscribing to topics: {:?}", topics);
    consumer
        .subscribe(&topics)
        .expect("Cannot subscribe to specified topics");

    consumer
}
