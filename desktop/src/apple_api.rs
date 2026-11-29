//! Direct, read-only App Store Connect API client for desktop clients.
//!
//! Credentials and signing keys stay in process memory. This module never logs
//! request headers, private keys, response bodies, or Apple error payloads.

use base64::{
    engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD},
    Engine as _,
};
use p256::ecdsa::{signature::Signer, Signature, SigningKey};
use p256::pkcs8::DecodePrivateKey;
use reqwest::{redirect::Policy, Client, StatusCode};
use serde::Deserialize;
use serde_json::Value;
use std::{
    collections::HashSet,
    time::{SystemTime, UNIX_EPOCH},
};
use url::Url;
use zeroize::Zeroizing;

const APPLE_API_ORIGIN: &str = "https://api.appstoreconnect.apple.com";
const MAX_PAGES: usize = 20;
const MAX_RECORDS: usize = 4_000;

/// A local App Store Connect API connection. Never derive Debug for this type.
pub struct AppleApiCredentials {
    pub issuer_id: String,
    pub key_id: String,
    private_key_pem: Zeroizing<String>,
}

impl AppleApiCredentials {
    /// Validate metadata and parse the PKCS#8 P-256 key before accepting it.
    pub fn new(
        issuer_id: impl Into<String>,
        key_id: impl Into<String>,
        private_key_pem: impl Into<String>,
    ) -> Result<Self, AppleApiError> {
        let issuer_id = issuer_id.into();
        let key_id = key_id.into();
        let private_key_pem = private_key_pem.into();
        if issuer_id.trim().is_empty() || key_id.trim().is_empty() {
            return Err(AppleApiError::InvalidCredentials);
        }
        SigningKey::from_pkcs8_pem(&private_key_pem)
            .map_err(|_| AppleApiError::InvalidCredentials)?;
        Ok(Self {
            issuer_id,
            key_id,
            private_key_pem: Zeroizing::new(private_key_pem),
        })
    }

    fn signing_key(&self) -> Result<SigningKey, AppleApiError> {
        SigningKey::from_pkcs8_pem(self.private_key_pem.as_str())
            .map_err(|_| AppleApiError::InvalidCredentials)
    }
}

/// Deliberately generic Apple resource attributes; callers choose what to show.
#[derive(Clone, Debug, Deserialize, serde::Serialize, PartialEq)]
pub struct AppleResource {
    pub id: String,
    #[serde(rename = "type")]
    pub resource_type: String,
    #[serde(default)]
    pub attributes: Value,
}

/// Inventory is scoped to the API key/team context used to construct the client.
#[derive(Clone, Debug, Default, serde::Serialize, PartialEq)]
pub struct AppleTeamInventory {
    pub devices: Vec<AppleResource>,
    pub certificates: Vec<AppleResource>,
    pub profiles: Vec<AppleResource>,
    pub bundle_ids: Vec<AppleResource>,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum AppleApiError {
    #[error("The App Store Connect API credentials are invalid.")]
    InvalidCredentials,
    #[error("Apple API authentication token could not be created.")]
    TokenCreation,
    #[error("Apple API request failed (HTTP {0}). Check key permissions and team access.")]
    Http(StatusCode),
    #[error("Apple API returned an unexpected response.")]
    InvalidResponse,
    #[error("Apple API pagination link was not trusted.")]
    UntrustedPagination,
    #[error("Apple API pagination exceeded the safety limit.")]
    PaginationLimit,
    #[error("The stored certificate signing request is invalid.")]
    InvalidCsr,
    #[error("Apple API network request failed.")]
    Network,
}

/// Certificate types supported by the desktop iOS signing workflow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppleCertificateType {
    IosDevelopment,
    IosDistribution,
}

impl AppleCertificateType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::IosDevelopment => "IOS_DEVELOPMENT",
            Self::IosDistribution => "IOS_DISTRIBUTION",
        }
    }
}

/// Public certificate returned by Apple's certificate-creation endpoint.
pub struct IssuedAppleCertificate {
    pub id: String,
    pub certificate_der: Vec<u8>,
    pub display_name: Option<String>,
    pub serial_number: Option<String>,
    pub expiration_date: Option<String>,
    pub certificate_type: String,
}

fn certificate_request_body(csr_pem: &str, certificate_type: AppleCertificateType) -> Value {
    serde_json::json!({
        "data": {
            "type": "certificates",
            "attributes": {
                "certificateType": certificate_type.as_str(),
                "csrContent": csr_pem
            }
        }
    })
}

fn certificate_read_url(certificate_id: &str) -> Result<Url, AppleApiError> {
    if certificate_id.is_empty()
        || certificate_id.len() > 128
        || certificate_id.chars().any(char::is_control)
    {
        return Err(AppleApiError::InvalidResponse);
    }
    let mut url = Url::parse(&format!("{APPLE_API_ORIGIN}/v1/certificates/"))
        .map_err(|_| AppleApiError::InvalidResponse)?;
    url.path_segments_mut()
        .map_err(|_| AppleApiError::InvalidResponse)?
        .push(certificate_id);
    url.query_pairs_mut().append_pair(
        "fields[certificates]",
        "certificateContent,certificateType,displayName,serialNumber,expirationDate",
    );
    validate_apple_url(&url)?;
    Ok(url)
}

fn valid_csr_pem(csr_pem: &str) -> bool {
    const BEGIN: &str = "-----BEGIN CERTIFICATE REQUEST-----";
    const END: &str = "-----END CERTIFICATE REQUEST-----";
    if csr_pem.len() > 16 * 1024
        || !csr_pem.starts_with(BEGIN)
        || !csr_pem.trim_end().ends_with(END)
    {
        return false;
    }
    let Some(start) = csr_pem.find(BEGIN).map(|index| index + BEGIN.len()) else {
        return false;
    };
    let Some(end) = csr_pem.rfind(END) else {
        return false;
    };
    if end <= start {
        return false;
    }
    let payload: String = csr_pem[start..end]
        .chars()
        .filter(|character| !character.is_whitespace())
        .collect();
    !payload.is_empty() && STANDARD.decode(payload).is_ok()
}

pub struct AppleApiClient {
    credentials: AppleApiCredentials,
    http: Client,
}

impl AppleApiClient {
    pub fn new(credentials: AppleApiCredentials) -> Result<Self, AppleApiError> {
        let http = Client::builder()
            .https_only(true)
            .redirect(Policy::none())
            .timeout(std::time::Duration::from_secs(30))
            .build()
            .map_err(|_| AppleApiError::Network)?;
        Ok(Self { credentials, http })
    }

    /// Create an iOS signing certificate using a CSR generated and retained locally.
    /// This is a production-changing Apple operation and is only called after explicit user action.
    pub async fn create_certificate(
        &self,
        csr_pem: &str,
        certificate_type: AppleCertificateType,
    ) -> Result<IssuedAppleCertificate, AppleApiError> {
        if !valid_csr_pem(csr_pem) {
            return Err(AppleApiError::InvalidCsr);
        }
        let url = Url::parse(&format!("{APPLE_API_ORIGIN}/v1/certificates"))
            .map_err(|_| AppleApiError::InvalidResponse)?;
        validate_apple_url(&url)?;
        let token = create_token(&self.credentials, unix_time()?)?;
        let body = certificate_request_body(csr_pem, certificate_type);
        let response = self
            .http
            .post(url)
            .bearer_auth(&token)
            .header(reqwest::header::CONTENT_TYPE, "application/json")
            .header(reqwest::header::ACCEPT, "application/json")
            .json(&body)
            .send()
            .await
            .map_err(|_| AppleApiError::Network)?;
        let status = response.status();
        if !status.is_success() {
            return Err(AppleApiError::Http(status));
        }
        let created: Value = response
            .json()
            .await
            .map_err(|_| AppleApiError::InvalidResponse)?;
        let id = created
            .get("data")
            .and_then(|row| row.get("id"))
            .and_then(Value::as_str)
            .ok_or(AppleApiError::InvalidResponse)?
            .to_owned();

        // Fetch the selectable certificateContent field instead of assuming POST returns DER.
        let read_url = certificate_read_url(&id)?;
        let read_response = self
            .http
            .get(read_url)
            .bearer_auth(&token)
            .header(reqwest::header::ACCEPT, "application/json")
            .send()
            .await
            .map_err(|_| AppleApiError::Network)?;
        let read_status = read_response.status();
        if !read_status.is_success() {
            return Err(AppleApiError::Http(read_status));
        }
        let value: Value = read_response
            .json()
            .await
            .map_err(|_| AppleApiError::InvalidResponse)?;
        let attributes = value
            .get("data")
            .and_then(|row| row.get("attributes"))
            .ok_or(AppleApiError::InvalidResponse)?;
        let content = attributes
            .get("certificateContent")
            .and_then(Value::as_str)
            .ok_or(AppleApiError::InvalidResponse)?;
        let certificate_der = STANDARD
            .decode(content)
            .map_err(|_| AppleApiError::InvalidResponse)?;
        if certificate_der.is_empty() || certificate_der.len() > 64 * 1024 {
            return Err(AppleApiError::InvalidResponse);
        }
        Ok(IssuedAppleCertificate {
            id,
            certificate_der,
            display_name: attributes
                .get("displayName")
                .and_then(Value::as_str)
                .map(str::to_owned),
            serial_number: attributes
                .get("serialNumber")
                .and_then(Value::as_str)
                .map(str::to_owned),
            expiration_date: attributes
                .get("expirationDate")
                .and_then(Value::as_str)
                .map(str::to_owned),
            certificate_type: attributes
                .get("certificateType")
                .and_then(Value::as_str)
                .unwrap_or(certificate_type.as_str())
                .to_owned(),
        })
    }

    /// Fetch the four read-only inventory collections supported by the iOS app.
    pub async fn fetch_inventory(&self) -> Result<AppleTeamInventory, AppleApiError> {
        let devices = self.fetch_collection("/v1/devices?limit=200").await?;
        let certificates = self.fetch_collection("/v1/certificates?limit=200").await?;
        let profiles = self.fetch_collection("/v1/profiles?limit=200").await?;
        let bundle_ids = self.fetch_collection("/v1/bundleIds?limit=200").await?;
        Ok(AppleTeamInventory {
            devices,
            certificates,
            profiles,
            bundle_ids,
        })
    }

    async fn fetch_collection(
        &self,
        initial_path: &str,
    ) -> Result<Vec<AppleResource>, AppleApiError> {
        let initial = Url::parse(&format!("{APPLE_API_ORIGIN}{initial_path}"))
            .map_err(|_| AppleApiError::InvalidResponse)?;
        validate_apple_url(&initial)?;
        let mut next = Some(initial);
        let mut visited = HashSet::new();
        let mut resources = Vec::new();
        let mut pages = 0usize;

        while let Some(url) = next.take() {
            validate_apple_url(&url)?;
            if !visited.insert(url.as_str().to_owned()) {
                return Err(AppleApiError::UntrustedPagination);
            }
            pages += 1;
            if pages > MAX_PAGES {
                return Err(AppleApiError::PaginationLimit);
            }

            let token = create_token(&self.credentials, unix_time()?)?;
            let response = self
                .http
                .get(url.clone())
                .bearer_auth(token)
                .header(reqwest::header::ACCEPT, "application/json")
                .send()
                .await
                .map_err(|_| AppleApiError::Network)?;
            let status = response.status();
            if !status.is_success() {
                return Err(AppleApiError::Http(status));
            }
            let page: ApplePage = response
                .json()
                .await
                .map_err(|_| AppleApiError::InvalidResponse)?;
            resources.extend(page.data);
            if resources.len() > MAX_RECORDS {
                return Err(AppleApiError::PaginationLimit);
            }
            next = match page.links.and_then(|links| links.next) {
                Some(link) => {
                    let resolved = url
                        .join(&link)
                        .map_err(|_| AppleApiError::UntrustedPagination)?;
                    validate_apple_url(&resolved)?;
                    Some(resolved)
                }
                None => None,
            };
        }
        Ok(resources)
    }
}

#[derive(Deserialize)]
struct ApplePage {
    #[serde(default)]
    data: Vec<AppleResource>,
    links: Option<AppleLinks>,
}

#[derive(Deserialize)]
struct AppleLinks {
    next: Option<String>,
}

fn unix_time() -> Result<u64, AppleApiError> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .map_err(|_| AppleApiError::TokenCreation)
}

fn create_token(
    credentials: &AppleApiCredentials,
    issued_at: u64,
) -> Result<String, AppleApiError> {
    create_token_with_key(
        &credentials.signing_key()?,
        &credentials.key_id,
        &credentials.issuer_id,
        issued_at,
    )
}

fn create_token_with_key(
    key: &SigningKey,
    key_id: &str,
    issuer_id: &str,
    issued_at: u64,
) -> Result<String, AppleApiError> {
    let header = serde_json::json!({ "alg": "ES256", "kid": key_id, "typ": "JWT" });
    let claims = serde_json::json!({
        "iss": issuer_id,
        "iat": issued_at,
        "exp": issued_at + 600,
        "aud": "appstoreconnect-v1"
    });
    let encoded_header = URL_SAFE_NO_PAD
        .encode(serde_json::to_vec(&header).map_err(|_| AppleApiError::TokenCreation)?);
    let encoded_claims = URL_SAFE_NO_PAD
        .encode(serde_json::to_vec(&claims).map_err(|_| AppleApiError::TokenCreation)?);
    let signing_input = format!("{encoded_header}.{encoded_claims}");
    let signature: Signature = key.sign(signing_input.as_bytes());
    Ok(format!(
        "{signing_input}.{}",
        URL_SAFE_NO_PAD.encode(signature.to_bytes())
    ))
}

fn validate_apple_url(url: &Url) -> Result<(), AppleApiError> {
    if url.scheme() != "https"
        || url.host_str() != Some("api.appstoreconnect.apple.com")
        || url.port_or_known_default() != Some(443)
        || !url.username().is_empty()
        || url.password().is_some()
        || !url.path().starts_with("/v1/")
    {
        return Err(AppleApiError::UntrustedPagination);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::engine::general_purpose::URL_SAFE_NO_PAD;
    use p256::ecdsa::signature::Verifier;

    fn test_key() -> SigningKey {
        SigningKey::from_bytes((&[7u8; 32]).into()).expect("valid test scalar")
    }

    #[test]
    fn jwt_has_apple_claims_and_verifiable_raw_es256_signature() {
        let key = test_key();
        let token = create_token_with_key(&key, "KEY123", "ISSUER123", 1_700_000_000).unwrap();
        let parts: Vec<_> = token.split('.').collect();
        assert_eq!(parts.len(), 3);
        let header: Value =
            serde_json::from_slice(&URL_SAFE_NO_PAD.decode(parts[0]).unwrap()).unwrap();
        let claims: Value =
            serde_json::from_slice(&URL_SAFE_NO_PAD.decode(parts[1]).unwrap()).unwrap();
        assert_eq!(header["alg"], "ES256");
        assert_eq!(header["kid"], "KEY123");
        assert_eq!(claims["iss"], "ISSUER123");
        assert_eq!(claims["aud"], "appstoreconnect-v1");
        assert_eq!(claims["iat"], 1_700_000_000);
        assert_eq!(claims["exp"], 1_700_000_600);
        let signature_bytes = URL_SAFE_NO_PAD.decode(parts[2]).unwrap();
        assert_eq!(signature_bytes.len(), 64);
        let signature = Signature::from_slice(&signature_bytes).unwrap();
        let verifying_key = key.verifying_key();
        verifying_key
            .verify(format!("{}.{}", parts[0], parts[1]).as_bytes(), &signature)
            .unwrap();
    }

    #[test]
    fn certificate_read_url_requests_binary_certificate_content_from_apple() {
        let url = certificate_read_url("cert-123").unwrap();
        assert_eq!(url.host_str(), Some("api.appstoreconnect.apple.com"));
        assert_eq!(url.path(), "/v1/certificates/cert-123");
        assert!(url.query().unwrap().contains("certificateContent"));
        assert!(certificate_read_url("bad\nidentifier").is_err());
    }

    #[test]
    fn certificate_request_keeps_pem_csr_text_unmodified() {
        let csr =
            "-----BEGIN CERTIFICATE REQUEST-----\nQUJDRA==\n-----END CERTIFICATE REQUEST-----\n";
        let body = certificate_request_body(csr, AppleCertificateType::IosDevelopment);
        assert_eq!(body["data"]["type"], "certificates");
        assert_eq!(
            body["data"]["attributes"]["certificateType"],
            "IOS_DEVELOPMENT"
        );
        assert_eq!(body["data"]["attributes"]["csrContent"], csr);
        assert!(valid_csr_pem(csr));
        assert!(!valid_csr_pem("not a CSR"));
    }

    #[test]
    fn credentials_reject_empty_metadata_and_invalid_key() {
        assert!(matches!(
            AppleApiCredentials::new("", "KEY", "not a key"),
            Err(AppleApiError::InvalidCredentials)
        ));
        assert!(matches!(
            AppleApiCredentials::new("ISSUER", "", "not a key"),
            Err(AppleApiError::InvalidCredentials)
        ));
    }

    #[test]
    fn pagination_accepts_only_apple_https_v1_urls() {
        let good =
            Url::parse("https://api.appstoreconnect.apple.com/v1/devices?cursor=abc").unwrap();
        assert!(validate_apple_url(&good).is_ok());
        for bad in [
            "http://api.appstoreconnect.apple.com/v1/devices",
            "https://evil.example/v1/devices",
            "https://api.appstoreconnect.apple.com.evil.example/v1/devices",
            "https://user@api.appstoreconnect.apple.com/v1/devices",
            "https://api.appstoreconnect.apple.com/v2/devices",
            "https://api.appstoreconnect.apple.com:444/v1/devices",
        ] {
            let url = Url::parse(bad).unwrap();
            assert_eq!(
                validate_apple_url(&url),
                Err(AppleApiError::UntrustedPagination),
                "{bad}"
            );
        }
    }

    #[test]
    fn apple_resources_decode_without_exposing_credentials() {
        let page: ApplePage = serde_json::from_str(
            r#"{"data":[{"type":"devices","id":"D1","attributes":{"name":"Test iPhone"}}]}"#,
        )
        .unwrap();
        assert_eq!(page.data[0].id, "D1");
        assert_eq!(page.data[0].attributes["name"], "Test iPhone");
    }
}
