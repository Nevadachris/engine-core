use reqwest::header::{HeaderMap, HeaderValue};
use serde::{Deserialize, Serialize};

use crate::error::ThirdwebError;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ThirdwebClientIdAndServiceKey {
    pub client_id: String,
    pub service_key: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ecosystem_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ecosystem_partner_id: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum ThirdwebAuth {
    ClientIdServiceKey(ThirdwebClientIdAndServiceKey),
    SecretKey(String),
}

impl ThirdwebAuth {
    pub fn to_header_map(&self) -> Result<HeaderMap, ThirdwebError> {
        match self {
            ThirdwebAuth::ClientIdServiceKey(creds) => {
                let mut headers = HeaderMap::new();
                headers.insert(
                    "x-client-id",
                    HeaderValue::from_str(&creds.client_id)
                        .map_err(|_| ThirdwebError::header_value("x-client-id".into()))?,
                );
                headers.insert(
                    "x-service-api-key",
                    HeaderValue::from_str(&creds.service_key)
                        .map_err(|_| ThirdwebError::header_value("x-service-api-key".into()))?,
                );
                if let Some(ecosystem_id) = &creds.ecosystem_id {
                    headers.insert(
                        "x-ecosystem-id",
                        HeaderValue::from_str(ecosystem_id)
                            .map_err(|_| ThirdwebError::header_value("x-ecosystem-id".into()))?,
                    );
                }
                if let Some(ecosystem_partner_id) = &creds.ecosystem_partner_id {
                    headers.insert(
                        "x-ecosystem-partner-id",
                        HeaderValue::from_str(ecosystem_partner_id).map_err(|_| {
                            ThirdwebError::header_value("x-ecosystem-partner-id".into())
                        })?,
                    );
                }
                Ok(headers)
            }
            ThirdwebAuth::SecretKey(secret_key) => {
                let mut headers = HeaderMap::new();
                headers.insert(
                    "x-secret-key",
                    HeaderValue::from_str(secret_key)
                        .map_err(|_| ThirdwebError::header_value("x-secret-key".into()))?,
                );
                Ok(headers)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::ThirdwebSerializationError;

    #[test]
    fn client_id_and_service_key_auth_sets_expected_headers() {
        let auth = ThirdwebAuth::ClientIdServiceKey(ThirdwebClientIdAndServiceKey {
            client_id: "client".to_string(),
            service_key: "service".to_string(),
            ecosystem_id: Some("ecosystem".to_string()),
            ecosystem_partner_id: Some("partner".to_string()),
        });

        let headers = auth.to_header_map().expect("headers should be created");

        assert_eq!(
            headers
                .get("x-client-id")
                .expect("x-client-id should exist")
                .to_str()
                .expect("header should be utf-8"),
            "client"
        );
        assert_eq!(
            headers
                .get("x-service-api-key")
                .expect("x-service-api-key should exist")
                .to_str()
                .expect("header should be utf-8"),
            "service"
        );
        assert_eq!(
            headers
                .get("x-ecosystem-id")
                .expect("x-ecosystem-id should exist")
                .to_str()
                .expect("header should be utf-8"),
            "ecosystem"
        );
        assert_eq!(
            headers
                .get("x-ecosystem-partner-id")
                .expect("x-ecosystem-partner-id should exist")
                .to_str()
                .expect("header should be utf-8"),
            "partner"
        );
    }

    #[test]
    fn secret_key_auth_sets_expected_header() {
        let auth = ThirdwebAuth::SecretKey("secret".to_string());
        let headers = auth.to_header_map().expect("headers should be created");

        assert_eq!(
            headers
                .get("x-secret-key")
                .expect("x-secret-key should exist")
                .to_str()
                .expect("header should be utf-8"),
            "secret"
        );
    }

    #[test]
    fn invalid_service_key_error_does_not_leak_the_key() {
        let bad_service_key = "bad\nservice".to_string();
        let auth = ThirdwebAuth::ClientIdServiceKey(ThirdwebClientIdAndServiceKey {
            client_id: "client".to_string(),
            service_key: bad_service_key.clone(),
            ecosystem_id: None,
            ecosystem_partner_id: None,
        });

        let err = auth
            .to_header_map()
            .expect_err("header value should be invalid");

        match err {
            ThirdwebError::SerializationError {
                error: ThirdwebSerializationError::HeaderValue { value },
            } => assert_eq!(value, "x-service-api-key"),
            other => panic!("unexpected error variant: {other:?}"),
        }
    }
}
