//! One-shot, directly connected TLS 1.3 P12 handoff server.
use if_addrs::{get_if_addrs, IfAddr};
use rcgen::generate_simple_self_signed;
use rustls::{
    pki_types::{PrivateKeyDer, PrivatePkcs8KeyDer},
    ServerConfig,
};
use sha2::{Digest, Sha256};
use std::{net::SocketAddr, sync::Arc, time::Duration};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
    task::JoinHandle,
    time::timeout,
};
use tokio_rustls::TlsAcceptor;
use uuid::Uuid;
use zeroize::Zeroizing;

const MAX_P12_BYTES: usize = 1024 * 1024;
const TOKEN_BYTES: usize = 32;

/// Non-secret connection details shown to the user for manual peer verification.
#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct P12HandoffInfo {
    pub hosts: Vec<String>,
    pub port: u16,
    pub one_time_token: String,
    pub tls_fingerprint_sha256: String,
    pub certificate_fingerprint_sha256: String,
}

pub struct StartedP12Handoff {
    pub info: P12HandoffInfo,
    pub task: JoinHandle<Result<(), PairingError>>,
}

#[derive(Debug, thiserror::Error)]
pub enum PairingError {
    #[error("The P12 output is empty or exceeds the transfer limit.")]
    InvalidP12,
    #[error("No usable local network address is available.")]
    NoLocalAddress,
    #[error("The local transfer listener could not be started.")]
    Listener,
    #[error("The temporary TLS identity could not be created.")]
    TlsIdentity,
    #[error("The phone did not connect before the handoff expired.")]
    Timeout,
    #[error("The incoming peer did not authenticate.")]
    Authentication,
    #[error("The P12 transfer failed.")]
    Transfer,
}

/// Start a one-connection TLS 1.3 listener. The P12 remains in memory and is
/// sent only after the phone presents the one-time token over the pinned TLS session.
pub async fn start_p12_handoff(
    p12: Zeroizing<Vec<u8>>,
    certificate_der: &[u8],
) -> Result<StartedP12Handoff, PairingError> {
    if p12.is_empty() || p12.len() > MAX_P12_BYTES || certificate_der.is_empty() {
        return Err(PairingError::InvalidP12);
    }
    let hosts = get_if_addrs()
        .map_err(|_| PairingError::NoLocalAddress)?
        .into_iter()
        .filter_map(|interface| match interface.addr {
            IfAddr::V4(address) if !interface.is_loopback() => Some(address.ip.to_string()),
            _ => None,
        })
        .collect::<Vec<_>>();
    if hosts.is_empty() {
        return Err(PairingError::NoLocalAddress);
    }

    let listener = TcpListener::bind("0.0.0.0:0")
        .await
        .map_err(|_| PairingError::Listener)?;
    let address: SocketAddr = listener.local_addr().map_err(|_| PairingError::Listener)?;
    let token = Uuid::new_v4().simple().to_string();

    let certified = generate_simple_self_signed(vec!["devportal.local".to_owned()])
        .map_err(|_| PairingError::TlsIdentity)?;
    let tls_der = certified.cert.der().clone();
    let tls_fingerprint = hex_sha256(tls_der.as_ref());
    let certificate_fingerprint = hex_sha256(certificate_der);
    let private_key =
        PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(certified.key_pair.serialize_der()));
    let config = ServerConfig::builder()
        .with_no_client_auth()
        .with_single_cert(vec![tls_der], private_key)
        .map_err(|_| PairingError::TlsIdentity)?;
    let acceptor = TlsAcceptor::from(Arc::new(config));

    let certificate_fingerprint_bytes: [u8; 32] = Sha256::digest(certificate_der).into();
    let info = P12HandoffInfo {
        hosts,
        port: address.port(),
        one_time_token: token.clone(),
        tls_fingerprint_sha256: tls_fingerprint,
        certificate_fingerprint_sha256: certificate_fingerprint,
    };

    let task = tokio::spawn(async move {
        let (stream, _) = timeout(Duration::from_secs(180), listener.accept())
            .await
            .map_err(|_| PairingError::Timeout)?
            .map_err(|_| PairingError::Listener)?;
        let mut stream = timeout(Duration::from_secs(20), acceptor.accept(stream))
            .await
            .map_err(|_| PairingError::Timeout)?
            .map_err(|_| PairingError::Transfer)?;
        let mut received_token = [0u8; TOKEN_BYTES];
        timeout(
            Duration::from_secs(10),
            stream.read_exact(&mut received_token),
        )
        .await
        .map_err(|_| PairingError::Timeout)?
        .map_err(|_| PairingError::Transfer)?;
        if !constant_time_equal(token.as_bytes(), &received_token) {
            return Err(PairingError::Authentication);
        }

        let mut header = [0u8; 72];
        header[..8].copy_from_slice(&(p12.len() as u64).to_be_bytes());
        header[8..40].copy_from_slice(&Sha256::digest(p12.as_slice()));
        header[40..72].copy_from_slice(&certificate_fingerprint_bytes);
        timeout(Duration::from_secs(20), stream.write_all(&header))
            .await
            .map_err(|_| PairingError::Timeout)?
            .map_err(|_| PairingError::Transfer)?;
        timeout(Duration::from_secs(60), stream.write_all(p12.as_slice()))
            .await
            .map_err(|_| PairingError::Timeout)?
            .map_err(|_| PairingError::Transfer)?;
        let _ = stream.shutdown().await;
        Ok(())
    });

    Ok(StartedP12Handoff { info, task })
}

fn hex_sha256(data: &[u8]) -> String {
    Sha256::digest(data)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn constant_time_equal(expected: &[u8], received: &[u8]) -> bool {
    if expected.len() != received.len() {
        return false;
    }
    expected
        .iter()
        .zip(received)
        .fold(0u8, |difference, (left, right)| difference | (left ^ right))
        == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_time_token_comparison_rejects_mismatch() {
        assert!(constant_time_equal(
            b"0123456789abcdef",
            b"0123456789abcdef"
        ));
        assert!(!constant_time_equal(
            b"0123456789abcdef",
            b"0123456789abcdeg"
        ));
        assert!(!constant_time_equal(b"short", b"longer"));
    }

    #[test]
    fn certificate_fingerprint_is_sha256_hex() {
        assert_eq!(hex_sha256(b"abc").len(), 64);
        assert_eq!(
            hex_sha256(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}
