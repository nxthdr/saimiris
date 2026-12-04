//! Unit tests for KafkaAuth parsing and the rdkafka settings it applies
use rdkafka::config::ClientConfig;
use saimiris::auth::KafkaAuth;
use saimiris::config::KafkaConfig;

fn config(protocol: &str) -> KafkaConfig {
    KafkaConfig {
        auth_protocol: protocol.to_string(),
        auth_sasl_username: "user".to_string(),
        auth_sasl_password: "secret".to_string(),
        auth_sasl_mechanism: "SCRAM-SHA-512".to_string(),
        ..Default::default()
    }
}

fn applied(protocol: &str) -> ClientConfig {
    let auth = KafkaAuth::from_config(&config(protocol)).unwrap();
    let mut client_config = ClientConfig::new();
    auth.apply(&mut client_config);
    client_config
}

#[test]
fn test_kafka_auth_plaintext() {
    let auth = KafkaAuth::from_config(&config("PLAINTEXT")).unwrap();
    assert!(matches!(auth, KafkaAuth::PlainText));
    let cc = applied("PLAINTEXT");
    assert_eq!(cc.get("security.protocol"), None);
    assert_eq!(cc.get("sasl.username"), None);
}

#[test]
fn test_kafka_auth_sasl_plaintext() {
    let auth = KafkaAuth::from_config(&config("SASL_PLAINTEXT")).unwrap();
    assert!(matches!(auth, KafkaAuth::SasalPlainText(_)));
    let cc = applied("SASL_PLAINTEXT");
    assert_eq!(cc.get("security.protocol"), Some("SASL_PLAINTEXT"));
    assert_eq!(cc.get("sasl.username"), Some("user"));
    assert_eq!(cc.get("sasl.password"), Some("secret"));
    assert_eq!(cc.get("sasl.mechanisms"), Some("SCRAM-SHA-512"));
}

#[test]
fn test_kafka_auth_sasl_ssl() {
    let auth = KafkaAuth::from_config(&config("SASL_SSL")).unwrap();
    assert!(matches!(auth, KafkaAuth::SaslSsl { ca_pem: None, .. }));
    let cc = applied("SASL_SSL");
    assert_eq!(cc.get("security.protocol"), Some("SASL_SSL"));
    assert_eq!(cc.get("sasl.username"), Some("user"));
    assert_eq!(cc.get("sasl.mechanisms"), Some("SCRAM-SHA-512"));
    assert_eq!(cc.get("ssl.ca.location"), Some("probe"));
    assert_eq!(
        cc.get("ssl.endpoint.identification.algorithm"),
        Some("https")
    );
}

#[test]
fn test_kafka_auth_invalid_protocol() {
    let err = KafkaAuth::from_config(&config("SSL")).err().unwrap();
    assert!(err.to_string().contains("SASL_SSL"));
}

#[test]
fn test_kafka_auth_sasl_ssl_private_ca() {
    const PEM: &str = "-----BEGIN CERTIFICATE-----\nMIIB\n-----END CERTIFICATE-----\n";
    let auth = KafkaAuth::from_config(&KafkaConfig {
        auth_ssl_ca_pem: Some(PEM.to_string()),
        ..config("SASL_SSL")
    })
    .unwrap();
    let mut cc = ClientConfig::new();
    auth.apply(&mut cc);
    assert_eq!(cc.get("security.protocol"), Some("SASL_SSL"));
    assert_eq!(cc.get("ssl.ca.pem"), Some(PEM));
    assert_eq!(cc.get("ssl.ca.location"), None);
}
