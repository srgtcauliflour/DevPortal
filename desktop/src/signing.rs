//! Local P-256 software-key and PKCS#10 CSR generation.
use rcgen::{CertificateParams, DistinguishedName, DnType, KeyPair, PKCS_ECDSA_P256_SHA256};
use p256::{ecdsa::SigningKey, elliptic_curve::sec1::ToEncodedPoint, pkcs8::DecodePrivateKey};
use x509_parser::prelude::{FromDer, PublicKey, X509Certificate};
use zeroize::Zeroizing;

pub struct GeneratedSigningRequest {
    pub private_key_pem: Zeroizing<String>,
    pub csr_pem: String,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum SigningError {
    #[error("The signing-key label is invalid.")]
    InvalidLabel,
    #[error("A P-256 signing key could not be generated.")]
    KeyGeneration,
    #[error("A PKCS#10 certificate signing request could not be generated.")]
    CsrGeneration,
    #[error("The Apple-issued certificate is invalid or does not match the local signing key.")]
    CertificateKeyMismatch,
}


/// Verify that an X.509 certificate contains the P-256 public key for a local PKCS#8 key.
pub fn verify_certificate_matches_key(
    certificate_der: &[u8],
    private_key_pem: &str,
) -> Result<(), SigningError> {
    let (remaining, certificate) =
        X509Certificate::from_der(certificate_der).map_err(|_| SigningError::CertificateKeyMismatch)?;
    if !remaining.is_empty() {
        return Err(SigningError::CertificateKeyMismatch);
    }

    let spki = certificate.public_key();
    let algorithm_oid = spki.algorithm.algorithm.to_id_string();
    let curve_oid = spki
        .algorithm
        .parameters
        .as_ref()
        .and_then(|parameters| parameters.as_oid().ok())
        .map(|oid| oid.to_id_string());
    if algorithm_oid != "1.2.840.10045.2.1" || curve_oid.as_deref() != Some("1.2.840.10045.3.1.7") {
        return Err(SigningError::CertificateKeyMismatch);
    }

    let PublicKey::EC(public_point) = spki
        .parsed()
        .map_err(|_| SigningError::CertificateKeyMismatch)?
    else {
        return Err(SigningError::CertificateKeyMismatch);
    };
    let private_key = SigningKey::from_pkcs8_pem(private_key_pem)
        .map_err(|_| SigningError::CertificateKeyMismatch)?;
    let expected = private_key.verifying_key().to_encoded_point(false);
    if public_point.data() != expected.as_bytes() {
        return Err(SigningError::CertificateKeyMismatch);
    }
    Ok(())
}

pub fn generate_p256_csr(label: &str) -> Result<GeneratedSigningRequest, SigningError> {
    let label = label.trim();
    if label.is_empty() || label.len() > 80 || label.chars().any(char::is_control) {
        return Err(SigningError::InvalidLabel);
    }

    let key_pair =
        KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256).map_err(|_| SigningError::KeyGeneration)?;
    let mut params =
        CertificateParams::new(Vec::<String>::new()).map_err(|_| SigningError::CsrGeneration)?;
    let mut subject = DistinguishedName::new();
    subject.push(DnType::CommonName, label);
    params.distinguished_name = subject;

    let csr = params
        .serialize_request(&key_pair)
        .map_err(|_| SigningError::CsrGeneration)?;
    let csr_pem = csr.pem().map_err(|_| SigningError::CsrGeneration)?;

    Ok(GeneratedSigningRequest {
        private_key_pem: Zeroizing::new(key_pair.serialize_pem()),
        csr_pem,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use p256::pkcs8::DecodePrivateKey;

    #[test]
    fn creates_p256_pkcs8_key_and_pkcs10_csr() {
        let generated = generate_p256_csr("DevPortal Test Certificate").unwrap();
        assert!(generated
            .private_key_pem
            .starts_with("-----BEGIN PRIVATE KEY-----"));
        assert!(generated
            .csr_pem
            .starts_with("-----BEGIN CERTIFICATE REQUEST-----"));
        assert!(
            p256::ecdsa::SigningKey::from_pkcs8_pem(generated.private_key_pem.as_str()).is_ok()
        );
    }

    #[test]
    fn verifies_certificate_public_key_matches_local_p256_key() {
        let key_pair = KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256).unwrap();
        let params = CertificateParams::new(Vec::<String>::new()).unwrap();
        let certificate = params.self_signed(&key_pair).unwrap();
        let key_pem = key_pair.serialize_pem();
        assert!(verify_certificate_matches_key(certificate.der().as_ref(), &key_pem).is_ok());

        let other_key = KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256).unwrap();
        assert_eq!(
            verify_certificate_matches_key(certificate.der().as_ref(), &other_key.serialize_pem()),
            Err(SigningError::CertificateKeyMismatch)
        );
    }

    #[test]
    fn rejects_invalid_subject_labels() {
        assert!(matches!(
            generate_p256_csr("  "),
            Err(SigningError::InvalidLabel)
        ));
        assert!(matches!(
            generate_p256_csr("bad\nlabel"),
            Err(SigningError::InvalidLabel)
        ));
    }
}
