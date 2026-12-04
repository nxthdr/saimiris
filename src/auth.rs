use anyhow::{anyhow, Result};
use rdkafka::config::ClientConfig;

use crate::config::KafkaConfig;

#[derive(Clone)]
pub struct SaslAuth {
    pub username: String,
    pub password: String,
    pub mechanism: String,
}

#[derive(Clone)]
pub enum KafkaAuth {
    SasalPlainText(SaslAuth),
    /// SASL over TLS. The broker certificate is verified against `ca_pem` when
    /// set, otherwise against the system CA store.
    SaslSsl {
        sasl: SaslAuth,
        ca_pem: Option<String>,
    },
    PlainText,
}

impl KafkaAuth {
    /// Build the authentication settings from the `auth_protocol` configuration value.
    pub fn from_config(config: &KafkaConfig) -> Result<Self> {
        let sasl = || SaslAuth {
            username: config.auth_sasl_username.clone(),
            password: config.auth_sasl_password.clone(),
            mechanism: config.auth_sasl_mechanism.clone(),
        };
        match config.auth_protocol.as_str() {
            "PLAINTEXT" => Ok(KafkaAuth::PlainText),
            "SASL_PLAINTEXT" => Ok(KafkaAuth::SasalPlainText(sasl())),
            "SASL_SSL" => Ok(KafkaAuth::SaslSsl {
                sasl: sasl(),
                ca_pem: config.auth_ssl_ca_pem.clone(),
            }),
            other => Err(anyhow!(
                "Invalid Kafka authentication protocol '{other}' \
                 (expected PLAINTEXT, SASL_PLAINTEXT or SASL_SSL)"
            )),
        }
    }

    /// Apply the security settings to an rdkafka client configuration.
    pub fn apply<'a>(&self, client_config: &'a mut ClientConfig) -> &'a mut ClientConfig {
        match self {
            KafkaAuth::PlainText => client_config,
            KafkaAuth::SasalPlainText(sasl) => {
                Self::set_sasl(client_config, sasl).set("security.protocol", "SASL_PLAINTEXT")
            }
            KafkaAuth::SaslSsl { sasl, ca_pem } => {
                Self::set_sasl(client_config, sasl)
                    .set("security.protocol", "SASL_SSL")
                    .set("ssl.endpoint.identification.algorithm", "https");
                match ca_pem {
                    Some(pem) => client_config.set("ssl.ca.pem", pem),
                    // Find the system CA bundle wherever the platform keeps it.
                    None => client_config.set("ssl.ca.location", "probe"),
                }
            }
        }
    }

    fn set_sasl<'a>(client_config: &'a mut ClientConfig, sasl: &SaslAuth) -> &'a mut ClientConfig {
        client_config
            .set("sasl.username", &sasl.username)
            .set("sasl.password", &sasl.password)
            .set("sasl.mechanisms", &sasl.mechanism)
    }
}
