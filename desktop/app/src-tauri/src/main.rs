#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use devportal_core::{
    apple_api::{AppleApiClient, AppleApiCredentials, AppleCertificateType, AppleResource},
    credential_vault::{CredentialVault, VaultError},
    pairing::{start_p12_handoff, P12HandoffInfo},
    signing::{create_pkcs12, generate_p256_csr, verify_certificate_matches_key},
};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};
use tauri::{AppHandle, Manager};
use zeroize::Zeroizing;

const MAX_P8_BYTES: u64 = 64 * 1024;
const MAX_ACCOUNTS: usize = 50;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct AccountRecord {
    id: String,
    label: String,
    issuer_id: String,
    key_id: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct AccountSummary {
    id: String,
    label: String,
    issuer_id: String,
    key_id: String,
}

impl From<AccountRecord> for AccountSummary {
    fn from(value: AccountRecord) -> Self {
        Self {
            id: value.id,
            label: value.label,
            issuer_id: value.issuer_id,
            key_id: value.key_id,
        }
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct InventorySummary {
    account: AccountSummary,
    devices: Vec<AppleResource>,
    certificates: Vec<AppleResource>,
    profiles: Vec<AppleResource>,
    bundle_ids: Vec<AppleResource>,
}

fn metadata_path(app: &AppHandle) -> Result<PathBuf, String> {
    let directory = app
        .path()
        .app_data_dir()
        .map_err(|_| "DevPortal local data directory is unavailable.".to_owned())?;
    fs::create_dir_all(&directory)
        .map_err(|_| "DevPortal could not initialise its local data directory.".to_owned())?;
    Ok(directory.join("apple-accounts.json"))
}

fn load_accounts(path: &Path) -> Result<Vec<AccountRecord>, String> {
    match fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .map_err(|_| "Saved Apple account metadata is invalid.".to_owned()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(_) => Err("DevPortal could not read local account metadata.".to_owned()),
    }
}

fn save_accounts(path: &Path, accounts: &[AccountRecord]) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(accounts)
        .map_err(|_| "DevPortal could not encode account metadata.".to_owned())?;
    let parent = path.parent().ok_or_else(|| "DevPortal local data directory is invalid.".to_owned())?;
    let mut temporary = tempfile::NamedTempFile::new_in(parent)
        .map_err(|_| "DevPortal could not prepare account metadata storage.".to_owned())?;
    temporary.write_all(&bytes)
        .map_err(|_| "DevPortal could not save account metadata.".to_owned())?;
    temporary.persist(path)
        .map_err(|_| "DevPortal could not finish saving account metadata.".to_owned())?;
    Ok(())
}

fn validate_account_fields(label: &str, issuer_id: &str, key_id: &str) -> Result<(), String> {
    let label = label.trim();
    if label.is_empty() || label.len() > 80 || label.chars().any(char::is_control) {
        return Err("Enter an account label of 1–80 printable characters.".to_owned());
    }
    if issuer_id.trim().is_empty() || issuer_id.len() > 128 {
        return Err("Enter a valid App Store Connect Issuer ID.".to_owned());
    }
    if key_id.trim().is_empty() || key_id.len() > 64 {
        return Err("Enter a valid App Store Connect Key ID.".to_owned());
    }
    Ok(())
}

fn safe_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-_".contains(&byte))
}

#[tauri::command]
fn list_accounts(app: AppHandle) -> Result<Vec<AccountSummary>, String> {
    let accounts = load_accounts(&metadata_path(&app)?)?;
    Ok(accounts.into_iter().map(AccountSummary::from).collect())
}

#[tauri::command]
async fn import_apple_account(
    app: AppHandle,
    label: String,
    issuer_id: String,
    key_id: String,
) -> Result<AccountSummary, String> {
    validate_account_fields(&label, &issuer_id, &key_id)?;
    let path = metadata_path(&app)?;
    tauri::async_runtime::spawn_blocking(move || {
        let selected = rfd::FileDialog::new()
            .set_title("Import App Store Connect API key")
            .add_filter("Apple API private key", &["p8"])
            .pick_file()
            .ok_or_else(|| "Import cancelled.".to_owned())?;

        let metadata = fs::metadata(&selected)
            .map_err(|_| "DevPortal could not read the selected key file.".to_owned())?;
        if metadata.len() == 0 || metadata.len() > MAX_P8_BYTES {
            return Err("The selected .p8 file is empty or exceeds 64 KiB.".to_owned());
        }
        let bytes = fs::read(&selected)
            .map_err(|_| "DevPortal could not read the selected key file.".to_owned())?;
        let pem = Zeroizing::new(
            String::from_utf8(bytes)
                .map_err(|_| "The selected .p8 file is not valid UTF-8 PEM.".to_owned())?,
        );

        let id = uuid::Uuid::new_v4().simple().to_string();
        let validated = AppleApiCredentials::new(
            issuer_id.clone(),
            key_id.clone(),
            pem.as_str().to_owned(),
        )
        .map_err(|_| "The selected key is not a valid PKCS#8 P-256 private key.".to_owned())?;
        drop(validated);

        let vault = CredentialVault::new().map_err(vault_error)?;
        vault
            .store_api_key(&id, pem.as_bytes())
            .map_err(vault_error)?;

        let mut accounts = load_accounts(&path)?;
        if accounts.len() >= MAX_ACCOUNTS {
            let _ = vault.delete_api_key(&id);
            return Err("The maximum of 50 local Apple account connections has been reached.".to_owned());
        }
        let record = AccountRecord {
            id,
            label: label.trim().to_owned(),
            issuer_id,
            key_id,
        };
        accounts.push(record.clone());
        if let Err(error) = save_accounts(&path, &accounts) {
            let _ = vault.delete_api_key(&record.id);
            return Err(error);
        }
        Ok(record.into())
    })
    .await
    .map_err(|_| "The secure account import task could not be completed.".to_owned())?
}

#[tauri::command]
async fn refresh_team_inventory(
    app: AppHandle,
    account_id: String,
) -> Result<InventorySummary, String> {
    if !safe_id(&account_id) {
        return Err("The selected Apple account identifier is invalid.".to_owned());
    }
    let accounts = load_accounts(&metadata_path(&app)?)?;
    let record = accounts
        .into_iter()
        .find(|account| account.id == account_id)
        .ok_or_else(|| "The selected Apple account no longer exists.".to_owned())?;

    let vault = CredentialVault::new().map_err(vault_error)?;
    let stored = vault
        .load_api_key(&record.id)
        .map_err(vault_error)?;
    let pem = Zeroizing::new(
        String::from_utf8(stored.to_vec())
            .map_err(|_| "The saved Apple API key is not valid UTF-8.".to_owned())?,
    );
    let credentials = AppleApiCredentials::new(
        record.issuer_id.clone(),
        record.key_id.clone(),
        pem.as_str().to_owned(),
    )
    .map_err(|_| "The saved Apple API key is invalid. Re-import this connection.".to_owned())?;
    let client = AppleApiClient::new(credentials)
        .map_err(|_| "The Apple API client could not be initialised.".to_owned())?;
    let inventory = client
        .fetch_inventory()
        .await
        .map_err(|error| error.to_string())?;

    Ok(InventorySummary {
        account: record.into(),
        devices: inventory.devices,
        certificates: inventory.certificates,
        profiles: inventory.profiles,
        bundle_ids: inventory.bundle_ids,
    })
}

#[tauri::command]
fn remove_apple_account(app: AppHandle, account_id: String) -> Result<(), String> {
    if !safe_id(&account_id) {
        return Err("The selected Apple account identifier is invalid.".to_owned());
    }
    let path = metadata_path(&app)?;
    let mut accounts = load_accounts(&path)?;
    let original_len = accounts.len();
    accounts.retain(|account| account.id != account_id);
    if accounts.len() == original_len {
        return Err("The selected Apple account no longer exists.".to_owned());
    }
    let vault = CredentialVault::new().map_err(vault_error)?;
    vault.delete_api_key(&account_id).map_err(vault_error)?;
    save_accounts(&path, &accounts)
}


#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct SigningCsrSummary {
    signing_key_id: String,
    csr_pem: String,
    algorithm: String,
}

#[tauri::command]
async fn generate_signing_csr(label: String) -> Result<SigningCsrSummary, String> {
    if label.trim().is_empty() || label.trim().len() > 80 || label.chars().any(char::is_control) {
        return Err("Enter a certificate label of 1–80 printable characters.".to_owned());
    }
    tauri::async_runtime::spawn_blocking(move || {
        let generated = generate_p256_csr(&label)
            .map_err(|_| "DevPortal could not generate the P-256 key and CSR.".to_owned())?;
        let id = uuid::Uuid::new_v4().simple().to_string();
        let vault = CredentialVault::new().map_err(vault_error)?;
        vault.store_signing_key(&id, generated.private_key_pem.as_bytes()).map_err(vault_error)?;
        if let Err(error) = vault.store_signing_csr(&id, generated.csr_pem.as_bytes()) {
            let _ = vault.delete_signing_key(&id);
            return Err(vault_error(error));
        }
        Ok(SigningCsrSummary {
            signing_key_id: id,
            csr_pem: generated.csr_pem,
            algorithm: "ECDSA P-256 / SHA-256".to_owned(),
        })
    }).await.map_err(|_| "The signing-key generation task could not be completed.".to_owned())?
}


#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct IssuedCertificateSummary {
    signing_key_id: String,
    apple_certificate_id: String,
    certificate_type: String,
    display_name: Option<String>,
    serial_number: Option<String>,
    expiration_date: Option<String>,
    key_match_verified: bool,
}

#[tauri::command]
async fn issue_apple_certificate(
    app: AppHandle,
    account_id: String,
    signing_key_id: String,
    certificate_type: String,
) -> Result<IssuedCertificateSummary, String> {
    if !safe_id(&account_id) || !safe_id(&signing_key_id) {
        return Err("The selected account or signing-key identifier is invalid.".to_owned());
    }
    let certificate_type = match certificate_type.as_str() {
        "IOS_DEVELOPMENT" => AppleCertificateType::IosDevelopment,
        "IOS_DISTRIBUTION" => AppleCertificateType::IosDistribution,
        _ => return Err("Choose a supported iOS certificate type.".to_owned()),
    };
    let accounts = load_accounts(&metadata_path(&app)?)?;
    let record = accounts
        .into_iter()
        .find(|account| account.id == account_id)
        .ok_or_else(|| "The selected Apple account no longer exists.".to_owned())?;

    let vault = CredentialVault::new().map_err(vault_error)?;
    let api_key = vault.load_api_key(&record.id).map_err(vault_error)?;
    let api_key_pem = Zeroizing::new(
        String::from_utf8(api_key.to_vec())
            .map_err(|_| "The saved Apple API key is not valid UTF-8.".to_owned())?,
    );
    let signing_key = vault.load_signing_key(&signing_key_id).map_err(vault_error)?;
    let signing_key_pem = Zeroizing::new(
        String::from_utf8(signing_key.to_vec())
            .map_err(|_| "The saved signing key is not valid UTF-8.".to_owned())?,
    );
    let csr = vault.load_signing_csr(&signing_key_id).map_err(vault_error)?;
    let csr_pem = Zeroizing::new(
        String::from_utf8(csr.to_vec())
            .map_err(|_| "The saved certificate request is not valid UTF-8.".to_owned())?,
    );

    let credentials = AppleApiCredentials::new(
        record.issuer_id,
        record.key_id,
        api_key_pem.as_str().to_owned(),
    )
    .map_err(|_| "The saved Apple API key is invalid. Re-import this connection.".to_owned())?;
    let client = AppleApiClient::new(credentials)
        .map_err(|_| "The Apple API client could not be initialised.".to_owned())?;
    let issued = client
        .create_certificate(csr_pem.as_str(), certificate_type)
        .await
        .map_err(|error| error.to_string())?;

    verify_certificate_matches_key(&issued.certificate_der, signing_key_pem.as_str())
        .map_err(|_| "Apple created a certificate, but its public key did not match the selected local signing key. The certificate was not saved.".to_owned())?;

    let stored_certificate_id = format!(
        "{}-{}-{}",
        signing_key_id,
        certificate_type.as_str().to_ascii_lowercase(),
        issued.id
    );
    vault
        .store_signing_certificate(&stored_certificate_id, &issued.certificate_der)
        .map_err(|_| "Apple issued the certificate and key matching passed, but the OS credential store could not save the certificate.".to_owned())?;

    Ok(IssuedCertificateSummary {
        signing_key_id,
        apple_certificate_id: issued.id,
        certificate_type: issued.certificate_type,
        display_name: issued.display_name,
        serial_number: issued.serial_number,
        expiration_date: issued.expiration_date,
        key_match_verified: true,
    })
}


#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct P12ExportSummary { file_name: String, byte_length: usize, key_match_verified: bool, round_trip_verified: bool }

#[tauri::command]
async fn export_signing_p12(
    signing_key_id: String, apple_certificate_id: String, certificate_type: String, password: String,
) -> Result<P12ExportSummary, String> {
    if !safe_id(&signing_key_id) || !safe_id(&apple_certificate_id) {
        return Err("The selected signing key or Apple certificate identifier is invalid.".to_owned());
    }
    let certificate_type = match certificate_type.as_str() {
        "IOS_DEVELOPMENT" => AppleCertificateType::IosDevelopment,
        "IOS_DISTRIBUTION" => AppleCertificateType::IosDistribution,
        _ => return Err("Choose a supported iOS certificate type.".to_owned()),
    };
    let password = Zeroizing::new(password);
    if !(12..=256).contains(&password.len()) || password.as_bytes().contains(&0) {
        return Err("Use a P12 password between 12 and 256 bytes.".to_owned());
    }
    tauri::async_runtime::spawn_blocking(move || {
        let vault = CredentialVault::new().map_err(vault_error)?;
        let key = vault.load_signing_key(&signing_key_id).map_err(vault_error)?;
        let key_pem = Zeroizing::new(String::from_utf8(key.to_vec())
            .map_err(|_| "The saved signing key is not valid UTF-8.".to_owned())?);
        let cert_id = format!("{}-{}-{}", signing_key_id, certificate_type.as_str().to_ascii_lowercase(), apple_certificate_id);
        let certificate = vault.load_signing_certificate(&cert_id).map_err(vault_error)?;
        let p12 = create_pkcs12(key_pem.as_str(), certificate.as_slice(), password.as_str())
            .map_err(|_| "DevPortal could not create and independently verify the password-protected P12 identity.".to_owned())?;
        let selected = rfd::FileDialog::new().set_title("Save verified DevPortal identity")
            .add_filter("PKCS#12 identity", &["p12"]).set_file_name("DevPortal-Identity.p12")
            .save_file().ok_or_else(|| "P12 export cancelled.".to_owned())?;
        let parent = selected.parent().ok_or_else(|| "The selected P12 destination is invalid.".to_owned())?;
        let mut temporary = tempfile::NamedTempFile::new_in(parent)
            .map_err(|_| "DevPortal could not prepare a secure P12 output file.".to_owned())?;
        temporary.write_all(p12.as_slice()).map_err(|_| "DevPortal could not write the P12 output.".to_owned())?;
        temporary.as_file().sync_all().map_err(|_| "DevPortal could not flush the P12 output to disk.".to_owned())?;
        temporary.persist(&selected).map_err(|_| "DevPortal could not finish saving the P12 output.".to_owned())?;
        let file_name = selected.file_name().and_then(|name| name.to_str())
            .unwrap_or("DevPortal-Identity.p12").to_owned();
        Ok(P12ExportSummary { file_name, byte_length: p12.len(), key_match_verified: true, round_trip_verified: true })
    }).await.map_err(|_| "The P12 export task could not be completed.".to_owned())?
}


#[tauri::command]
async fn send_signing_p12_to_iphone(
    signing_key_id: String,
    apple_certificate_id: String,
    certificate_type: String,
    password: String,
) -> Result<P12HandoffInfo, String> {
    if !safe_id(&signing_key_id) || !safe_id(&apple_certificate_id) {
        return Err("The selected signing key or Apple certificate identifier is invalid.".to_owned());
    }
    let certificate_type = match certificate_type.as_str() {
        "IOS_DEVELOPMENT" => AppleCertificateType::IosDevelopment,
        "IOS_DISTRIBUTION" => AppleCertificateType::IosDistribution,
        _ => return Err("Choose a supported iOS certificate type.".to_owned()),
    };
    let password = Zeroizing::new(password);
    if !(12..=256).contains(&password.len()) || password.as_bytes().contains(&0) {
        return Err("Use a P12 password between 12 and 256 bytes.".to_owned());
    }
    let vault = CredentialVault::new().map_err(vault_error)?;
    let key = vault.load_signing_key(&signing_key_id).map_err(vault_error)?;
    let key_pem = Zeroizing::new(String::from_utf8(key.to_vec())
        .map_err(|_| "The saved signing key is not valid UTF-8.".to_owned())?);
    let cert_id = format!("{}-{}-{}", signing_key_id, certificate_type.as_str().to_ascii_lowercase(), apple_certificate_id);
    let certificate = vault.load_signing_certificate(&cert_id).map_err(vault_error)?;
    let p12 = create_pkcs12(key_pem.as_str(), certificate.as_slice(), password.as_str())
        .map_err(|_| "DevPortal could not create and strictly verify the P12 identity.".to_owned())?;
    let started = start_p12_handoff(p12, certificate.as_slice())
        .await
        .map_err(|_| "DevPortal could not start the secure local iPhone handoff listener.".to_owned())?;
    let info = started.info;
    tauri::async_runtime::spawn(async move {
        let _ = started.task.await;
    });
    Ok(info)
}

fn vault_error(error: VaultError) -> String {
    match error {
        VaultError::Unavailable => {
            "The operating-system credential store is unavailable or locked. Unlock it and try again.".to_owned()
        }
        VaultError::CredentialNotFound => {
            "The saved API key is missing from the operating-system credential store.".to_owned()
        }
        VaultError::InvalidConnectionId => "The local account identifier is invalid.".to_owned(),
        VaultError::InvalidSecret => "The API key file is empty or too large.".to_owned(),
        VaultError::StorageOperationFailed => {
            "The operating-system credential store could not complete the operation.".to_owned()
        }
    }
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            list_accounts,
            import_apple_account,
            refresh_team_inventory,
            remove_apple_account,
            generate_signing_csr,
            issue_apple_certificate,
            export_signing_p12,
            send_signing_p12_to_iphone
        ])
        .run(tauri::generate_context!())
        .expect("failed to launch DevPortal desktop");
}

#[cfg(test)]
mod metadata_tests {
    use super::*;

    #[test]
    fn metadata_save_replaces_existing_file() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("apple-accounts.json");
        let first = vec![AccountRecord { id: "one".into(), label: "First".into(), issuer_id: "issuer".into(), key_id: "key1".into() }];
        let second = vec![AccountRecord { id: "two".into(), label: "Second".into(), issuer_id: "issuer".into(), key_id: "key2".into() }];
        save_accounts(&path, &first).unwrap();
        save_accounts(&path, &second).unwrap();
        let loaded = load_accounts(&path).unwrap();
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].id, "two");
    }
}
