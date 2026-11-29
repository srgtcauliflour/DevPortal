//! Native OS credential storage for desktop App Store Connect connections.
//!
//! Windows uses Windows Credential Manager; Linux uses Secret Service. If the
//! native store is unavailable or locked, operations fail closed. There is no
//! plaintext file, browser storage, or environment-variable fallback.

use keyring::{Entry, Error as KeyringError};
use zeroize::Zeroizing;

const SERVICE_NAME: &str = "org.devportal.desktop.apple-api";
const SIGNING_SERVICE_NAME: &str = "org.devportal.desktop.signing-keys";
const SIGNING_CSR_SERVICE_NAME: &str = "org.devportal.desktop.signing-csrs";
const SIGNING_CERTIFICATE_SERVICE_NAME: &str = "org.devportal.desktop.signing-certificates";
const MAX_SECRET_BYTES: usize = 64 * 1024;

/// A credential vault backed only by the platform's native secure store.
pub struct CredentialVault;

impl CredentialVault {
    /// Initialise the native store or fail closed.
    pub fn new() -> Result<Self, VaultError> {
        Entry::store_status()
            .as_ref()
            .map_err(|_| VaultError::Unavailable)?;
        Ok(Self)
    }

    /// Save one App Store Connect .p8 private key under a local connection ID.
    pub fn store_api_key(&self, connection_id: &str, secret: &[u8]) -> Result<(), VaultError> {
        validate_connection_id(connection_id)?;
        validate_secret(secret)?;
        let entry = Entry::new(SERVICE_NAME, connection_id).map_err(map_keyring_error)?;
        entry.set_secret(secret).map_err(map_keyring_error)
    }

    /// Store an exportable signing key in its own native-vault namespace.
    pub fn store_signing_key(&self, key_id: &str, secret: &[u8]) -> Result<(), VaultError> {
        validate_connection_id(key_id)?;
        validate_secret(secret)?;
        Entry::new(SIGNING_SERVICE_NAME, key_id)
            .map_err(map_keyring_error)?
            .set_secret(secret)
            .map_err(map_keyring_error)
    }

    /// Load a signing key into a zeroizing buffer.
    pub fn load_signing_key(&self, key_id: &str) -> Result<Zeroizing<Vec<u8>>, VaultError> {
        validate_connection_id(key_id)?;
        Entry::new(SIGNING_SERVICE_NAME, key_id)
            .map_err(map_keyring_error)?
            .get_secret()
            .map(Zeroizing::new)
            .map_err(map_keyring_error)
    }

    /// Delete a signing key from the native credential store.
    pub fn delete_signing_key(&self, key_id: &str) -> Result<(), VaultError> {
        validate_connection_id(key_id)?;
        Entry::new(SIGNING_SERVICE_NAME, key_id)
            .map_err(map_keyring_error)?
            .delete_credential()
            .map_err(map_keyring_error)
    }

    /// Save the exact CSR associated with a generated signing key.
    pub fn store_signing_csr(&self, key_id: &str, csr: &[u8]) -> Result<(), VaultError> {
        validate_connection_id(key_id)?;
        validate_secret(csr)?;
        Entry::new(SIGNING_CSR_SERVICE_NAME, key_id)
            .map_err(map_keyring_error)?
            .set_secret(csr)
            .map_err(map_keyring_error)
    }

    /// Load the CSR associated with a generated signing key.
    pub fn load_signing_csr(&self, key_id: &str) -> Result<Zeroizing<Vec<u8>>, VaultError> {
        validate_connection_id(key_id)?;
        Entry::new(SIGNING_CSR_SERVICE_NAME, key_id)
            .map_err(map_keyring_error)?
            .get_secret()
            .map(Zeroizing::new)
            .map_err(map_keyring_error)
    }

    /// Save Apple's verified public certificate for later identity packaging.
    pub fn store_signing_certificate(
        &self,
        certificate_id: &str,
        der: &[u8],
    ) -> Result<(), VaultError> {
        validate_connection_id(certificate_id)?;
        validate_secret(der)?;
        Entry::new(SIGNING_CERTIFICATE_SERVICE_NAME, certificate_id)
            .map_err(map_keyring_error)?
            .set_secret(der)
            .map_err(map_keyring_error)
    }

    /// Load a previously verified Apple certificate.
    pub fn load_signing_certificate(
        &self,
        certificate_id: &str,
    ) -> Result<Zeroizing<Vec<u8>>, VaultError> {
        validate_connection_id(certificate_id)?;
        Entry::new(SIGNING_CERTIFICATE_SERVICE_NAME, certificate_id)
            .map_err(map_keyring_error)?
            .get_secret()
            .map(Zeroizing::new)
            .map_err(map_keyring_error)
    }

    /// Load key bytes into a zeroizing buffer. Callers should keep its lifetime short.
    pub fn load_api_key(&self, connection_id: &str) -> Result<Zeroizing<Vec<u8>>, VaultError> {
        validate_connection_id(connection_id)?;
        let entry = Entry::new(SERVICE_NAME, connection_id).map_err(map_keyring_error)?;
        entry
            .get_secret()
            .map(Zeroizing::new)
            .map_err(map_keyring_error)
    }

    /// Delete a connection's API private key from the native credential store.
    pub fn delete_api_key(&self, connection_id: &str) -> Result<(), VaultError> {
        validate_connection_id(connection_id)?;
        let entry = Entry::new(SERVICE_NAME, connection_id).map_err(map_keyring_error)?;
        entry.delete_credential().map_err(map_keyring_error)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub enum VaultError {
    #[error("The operating-system credential store is unavailable or locked.")]
    Unavailable,
    #[error("No credential exists for this Apple API connection.")]
    CredentialNotFound,
    #[error("The credential store operation failed.")]
    StorageOperationFailed,
    #[error("The connection identifier is invalid.")]
    InvalidConnectionId,
    #[error("The secret is empty or exceeds the supported size.")]
    InvalidSecret,
}

fn validate_connection_id(connection_id: &str) -> Result<(), VaultError> {
    if connection_id.is_empty()
        || connection_id.len() > 128
        || !connection_id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-_".contains(&byte))
    {
        return Err(VaultError::InvalidConnectionId);
    }
    Ok(())
}

fn validate_secret(secret: &[u8]) -> Result<(), VaultError> {
    if secret.is_empty() || secret.len() > MAX_SECRET_BYTES {
        return Err(VaultError::InvalidSecret);
    }
    Ok(())
}

fn map_keyring_error(error: KeyringError) -> VaultError {
    match error {
        KeyringError::NoEntry => VaultError::CredentialNotFound,
        KeyringError::NoDefaultStore
        | KeyringError::NoStorageAccess(_)
        | KeyringError::PlatformFailure(_) => VaultError::Unavailable,
        _ => VaultError::StorageOperationFailed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn connection_ids_are_scoped_and_path_safe() {
        assert!(validate_connection_id("account-01_ABC").is_ok());
        let too_long = "x".repeat(129);
        for invalid in [
            "",
            "../account",
            "account/name",
            "account\n",
            too_long.as_str(),
        ] {
            assert_eq!(
                validate_connection_id(invalid),
                Err(VaultError::InvalidConnectionId)
            );
        }
    }

    #[test]
    fn empty_and_oversized_secrets_are_rejected() {
        assert_eq!(validate_secret(&[]), Err(VaultError::InvalidSecret));
        assert_eq!(
            validate_secret(&vec![0u8; MAX_SECRET_BYTES + 1]),
            Err(VaultError::InvalidSecret)
        );
        assert!(validate_secret(b"-----BEGIN PRIVATE KEY-----").is_ok());
    }

    #[test]
    fn missing_native_store_is_not_replaced_with_plaintext_storage() {
        assert_eq!(
            map_keyring_error(KeyringError::NoDefaultStore),
            VaultError::Unavailable
        );
        assert_eq!(
            map_keyring_error(KeyringError::NoEntry),
            VaultError::CredentialNotFound
        );
    }
}
