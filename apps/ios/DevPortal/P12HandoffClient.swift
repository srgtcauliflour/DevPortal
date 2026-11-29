import Foundation
import Network
import Security
import CryptoKit

struct ReceivedP12 {
    let data: Data
    let certificateFingerprintSHA256: String
}

/// Direct TLS 1.3 client. The desktop's ephemeral self-signed certificate is
/// accepted only when its DER SHA-256 exactly matches the fingerprint entered by the user.
enum P12HandoffClient {
    enum HandoffError: LocalizedError {
        case invalidConnectionDetails
        case connectionFailed
        case transferFailed
        case invalidPayload
        case digestMismatch

        var errorDescription: String? {
            switch self {
            case .invalidConnectionDetails: return "Check the desktop address, port, one-time token and TLS fingerprint."
            case .connectionFailed: return "DevPortal could not establish a pinned TLS connection to the desktop."
            case .transferFailed: return "The desktop connection ended before the P12 transfer completed."
            case .invalidPayload: return "The desktop returned an invalid or oversized P12 transfer."
            case .digestMismatch: return "The received P12 failed its SHA-256 integrity check."
            }
        }
    }

    static func receive(
        host: String,
        port: UInt16,
        token: String,
        tlsFingerprintSHA256: String
    ) async throws -> ReceivedP12 {
        guard !host.isEmpty,
              port > 0,
              token.utf8.count == 32,
              token.utf8.allSatisfy { byte in (48...57).contains(byte) || (65...70).contains(byte) || (97...102).contains(byte) },
              let expectedFingerprint = Data(hex: tlsFingerprintSHA256),
              expectedFingerprint.count == 32 else {
            throw HandoffError.invalidConnectionDetails
        }

        let queue = DispatchQueue(label: "org.devportal.p12-handoff")
        let tls = NWProtocolTLS.Options()
        sec_protocol_options_set_min_tls_protocol_version(tls.securityProtocolOptions, .TLSv13)
        sec_protocol_options_set_verify_block(tls.securityProtocolOptions, { _, trust, complete in
            let secTrust = sec_trust_copy_ref(trust).takeRetainedValue()
            guard let chain = SecTrustCopyCertificateChain(secTrust) as? [SecCertificate],
                  let certificate = chain.first else {
                complete(false)
                return
            }
            let der = SecCertificateCopyData(certificate) as Data
            let actual = Data(SHA256.hash(data: der))
            complete(actual == expectedFingerprint)
        }, queue)

        let parameters = NWParameters(tls: tls)
        guard let nwPort = NWEndpoint.Port(rawValue: port) else {
            throw HandoffError.invalidConnectionDetails
        }
        let connection = NWConnection(host: NWEndpoint.Host(host), port: nwPort, using: parameters)
        defer { connection.cancel() }

        try await waitUntilReady(connection, queue: queue)
        try await send(Data(token.utf8), over: connection)
        let header = try await receiveExactly(72, over: connection)
        let length = header.prefix(8).reduce(UInt64(0)) { ($0 << 8) | UInt64($1) }
        guard length > 0, length <= 1_048_576 else {
            throw HandoffError.invalidPayload
        }
        let expectedDigest = header.subdata(in: 8..<40)
        let expectedCertificateFingerprint = header.subdata(in: 40..<72)
        let p12 = try await receiveExactly(Int(length), over: connection)
        guard Data(SHA256.hash(data: p12)) == expectedDigest else {
            throw HandoffError.digestMismatch
        }
        return ReceivedP12(
            data: p12,
            certificateFingerprintSHA256: expectedCertificateFingerprint.map { String(format: "%02x", $0) }.joined()
        )
    }

    private static func waitUntilReady(_ connection: NWConnection, queue: DispatchQueue) async throws {
        try await withCheckedThrowingContinuation { (continuation: CheckedContinuation<Void, Error>) in
            connection.stateUpdateHandler = { state in
                switch state {
                case .ready:
                    connection.stateUpdateHandler = nil
                    continuation.resume()
                case .failed:
                    connection.stateUpdateHandler = nil
                    continuation.resume(throwing: HandoffError.connectionFailed)
                case .cancelled:
                    connection.stateUpdateHandler = nil
                    continuation.resume(throwing: HandoffError.connectionFailed)
                default:
                    break
                }
            }
            connection.start(queue: queue)
        }
    }

    private static func send(_ data: Data, over connection: NWConnection) async throws {
        try await withCheckedThrowingContinuation { (continuation: CheckedContinuation<Void, Error>) in
            connection.send(content: data, completion: .contentProcessed { error in
                if error != nil {
                    continuation.resume(throwing: HandoffError.transferFailed)
                } else {
                    continuation.resume()
                }
            })
        }
    }

    private static func receiveExactly(_ count: Int, over connection: NWConnection) async throws -> Data {
        var output = Data()
        while output.count < count {
            let remaining = count - output.count
            let chunk: Data = try await withCheckedThrowingContinuation { continuation in
                connection.receive(minimumIncompleteLength: 1, maximumLength: remaining) { content, _, complete, error in
                    if error != nil {
                        continuation.resume(throwing: HandoffError.transferFailed)
                    } else if let content, !content.isEmpty {
                        continuation.resume(returning: content)
                    } else if complete {
                        continuation.resume(throwing: HandoffError.transferFailed)
                    } else {
                        continuation.resume(returning: Data())
                    }
                }
            }
            if !chunk.isEmpty { output.append(chunk) }
        }
        return output
    }
}

private extension Data {
    init?(hex: String) {
        guard hex.count == 64 else { return nil }
        var result = Data()
        var index = hex.startIndex
        for _ in 0..<32 {
            let next = hex.index(index, offsetBy: 2)
            guard let byte = UInt8(hex[index..<next], radix: 16) else { return nil }
            result.append(byte)
            index = next
        }
        self = result
    }
}
