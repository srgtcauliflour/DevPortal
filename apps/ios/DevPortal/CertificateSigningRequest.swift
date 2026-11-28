import Foundation
import CryptoKit

enum CSRGenerationError: LocalizedError {
    case invalidCommonName

    var errorDescription: String? {
        switch self {
        case .invalidCommonName: return "Enter a valid certificate common name."
        }
    }
}

/// Creates a standards-compliant PKCS#10 request using a fresh P-256 key.
/// The private key never leaves the device.
enum CertificateSigningRequest {
    static func generate(commonName: String) throws -> (pem: String, privateKey: Data) {
        let name = commonName.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !name.isEmpty else { throw CSRGenerationError.invalidCommonName }

        let key = P256.Signing.PrivateKey()
        let subject = sequence(set(sequence(
            oid([0x55, 0x04, 0x03]) + utf8String(name)
        )))
        let algorithm = sequence(
            oid([0x2A, 0x86, 0x48, 0xCE, 0x3D, 0x02, 0x01]) +
            oid([0x2A, 0x86, 0x48, 0xCE, 0x3D, 0x03, 0x01, 0x07])
        )
        let publicKeyInfo = sequence(algorithm + bitString(key.publicKey.x963Representation))
        let requestInfo = sequence(integerZero() + subject + publicKeyInfo + tagged(0, Data()))
        let signature = try key.signature(for: requestInfo)
        let signatureAlgorithm = sequence(oid([0x2A, 0x86, 0x48, 0xCE, 0x3D, 0x04, 0x03, 0x02]))
        let request = sequence(requestInfo + signatureAlgorithm + bitString(signature.derRepresentation))
        let encoded = request.base64EncodedString(options: [.lineLength64Characters, .endLineWithLineFeed])
        let pem = "-----BEGIN CERTIFICATE REQUEST-----\n\(encoded)-----END CERTIFICATE REQUEST-----\n"
        return (pem, key.rawRepresentation)
    }

    private static func length(_ count: Int) -> Data {
        if count < 128 { return Data([UInt8(count)]) }
        var value = count
        var bytes: [UInt8] = []
        while value > 0 { bytes.insert(UInt8(value & 0xff), at: 0); value >>= 8 }
        return Data([0x80 | UInt8(bytes.count)] + bytes)
    }

    private static func tlv(_ tag: UInt8, _ content: Data) -> Data {
        Data([tag]) + length(content.count) + content
    }

    private static func sequence(_ content: Data) -> Data { tlv(0x30, content) }
    private static func set(_ content: Data) -> Data { tlv(0x31, content) }
    private static func bitString(_ content: Data) -> Data { tlv(0x03, Data([0]) + content) }
    private static func utf8String(_ value: String) -> Data { tlv(0x0C, Data(value.utf8)) }
    private static func integerZero() -> Data { Data([0x02, 0x01, 0x00]) }
    private static func tagged(_ tag: UInt8, _ content: Data) -> Data { tlv(0xA0 | tag, content) }
    private static func oid(_ bytes: [UInt8]) -> Data { tlv(0x06, Data(bytes)) }
}
