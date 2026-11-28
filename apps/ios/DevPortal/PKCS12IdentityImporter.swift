import Foundation
import Security
import CryptoKit

struct PKCS12IdentitySummary {
    let displayName: String
    let fingerprintSHA256: String
}

/// Validates a PKCS#12 identity without persisting its password.
/// Only P-256 EC identities are accepted by this first import milestone.
enum PKCS12IdentityImporter {
    enum ImportError: LocalizedError {
        case incorrectPasswordOrInvalidFile
        case noIdentity
        case unsupportedKey
        case keyCertificateMismatch
        case keyUnavailable

        var errorDescription: String? {
            switch self {
            case .incorrectPasswordOrInvalidFile:
                return "The P12 file could not be opened. Check the file and password."
            case .noIdentity:
                return "The P12 file does not contain a certificate and private-key identity."
            case .unsupportedKey:
                return "This first release supports exportable P-256 EC signing identities."
            case .keyCertificateMismatch:
                return "The private key does not match the certificate in this P12 file."
            case .keyUnavailable:
                return "The identity's public or private key could not be inspected."
            }
        }
    }

    static func validate(data: Data, password: String) throws -> PKCS12IdentitySummary {
        guard !password.isEmpty else { throw ImportError.incorrectPasswordOrInvalidFile }
        let options = [kSecImportExportPassphrase as String: password] as CFDictionary
        var rawItems: CFArray?
        let status = SecPKCS12Import(data as CFData, options, &rawItems)
        guard status == errSecSuccess,
              let entries = rawItems as? [[String: Any]] else {
            throw ImportError.incorrectPasswordOrInvalidFile
        }

        for entry in entries {
            guard let identityValue = entry[kSecImportItemIdentity as String] else { continue }
            let identity = identityValue as! SecIdentity
            var certificate: SecCertificate?
            var privateKey: SecKey?
            guard SecIdentityCopyCertificate(identity, &certificate) == errSecSuccess,
                  SecIdentityCopyPrivateKey(identity, &privateKey) == errSecSuccess,
                  let certificate, let privateKey else {
                throw ImportError.keyUnavailable
            }

            guard let attributes = SecKeyCopyAttributes(privateKey) as? [String: Any],
                  (attributes[kSecAttrKeyType as String] as? String) == (kSecAttrKeyTypeECSECPrimeRandom as String),
                  (attributes[kSecAttrKeySizeInBits as String] as? Int) == 256 else {
                throw ImportError.unsupportedKey
            }
            guard let certificatePublicKey = SecCertificateCopyKey(certificate),
                  let privatePublicKey = SecKeyCopyPublicKey(privateKey),
                  let certificatePoint = SecKeyCopyExternalRepresentation(certificatePublicKey, nil) as Data?,
                  let privatePoint = SecKeyCopyExternalRepresentation(privatePublicKey, nil) as Data? else {
                throw ImportError.keyUnavailable
            }
            guard certificatePoint == privatePoint else { throw ImportError.keyCertificateMismatch }

            let subject = SecCertificateCopySubjectSummary(certificate) as String? ?? "Imported Apple signing identity"
            let fingerprint = SHA256.hash(data: SecCertificateCopyData(certificate) as Data)
                .map { String(format: "%02x", $0) }.joined()
            return PKCS12IdentitySummary(displayName: subject, fingerprintSHA256: fingerprint)
        }
        throw ImportError.noIdentity
    }
}
