//! Local P-256 software-key and PKCS#10 CSR generation.
use rcgen::{CertificateParams, DistinguishedName, DnType, KeyPair, PKCS_ECDSA_P256_SHA256};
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
}

pub fn generate_p256_csr(label: &str) -> Result<GeneratedSigningRequest, SigningError> {
    let label = label.trim();
    if label.is_empty() || label.len() > 80 || label.chars().any(char::is_control) {
        return Err(SigningError::InvalidLabel);
    }

    let key_pair =
        KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256).map_err(|_| SigningError::KeyGeneration)?;
    let mut params = CertificateParams::new(Vec::<String>::new())
        .map_err(|_| SigningError::CsrGeneration)?;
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
