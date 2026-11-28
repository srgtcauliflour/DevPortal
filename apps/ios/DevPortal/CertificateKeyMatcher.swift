import Foundation
import Security
import CryptoKit

enum CertificateKeyMatcher {
    enum MatchError: LocalizedError {
        case invalidCertificate
        case unavailablePublicKey
        case mismatch

        var errorDescription: String? {
            switch self {
            case .invalidCertificate: return "Apple returned certificate data that iOS could not parse."
            case .unavailablePublicKey: return "The certificate's public key could not be read."
            case .mismatch: return "This certificate does not match the private key generated for its CSR. It was not saved for export."
            }
        }
    }

    /// Compares the certificate's uncompressed P-256 public point with the
    /// public point derived from the locally-held private key.
    static func verify(certificateDER: Data, privateKeyRaw: Data) throws {
        let privateKey = try P256.Signing.PrivateKey(rawRepresentation: privateKeyRaw)
        guard let certificate = SecCertificateCreateWithData(nil, certificateDER as CFData) else {
            throw MatchError.invalidCertificate
        }
        guard let publicKey = SecCertificateCopyKey(certificate) else {
            throw MatchError.unavailablePublicKey
        }
        var error: Unmanaged<CFError>?
        guard let external = SecKeyCopyExternalRepresentation(publicKey, &error) as Data? else {
            throw MatchError.unavailablePublicKey
        }
        guard external == privateKey.publicKey.x963Representation else {
            throw MatchError.mismatch
        }
    }
}
