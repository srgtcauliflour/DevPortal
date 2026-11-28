import Foundation

enum SigningKeyStoreError: Error {
    case invalidKey
}

/// Signing keys are device-only Keychain items and are not included in CSR exports.
struct SigningKeyStore {
    private let vault = KeychainVault()
    private let service = "com.devportal.signing-key"

    func save(_ rawRepresentation: Data, id: UUID) throws {
        try vault.save(rawRepresentation, account: id.uuidString, service: service)
    }

    func load(id: UUID) throws -> P256KeyMaterial {
        let data = try vault.load(account: id.uuidString, service: service)
        return P256KeyMaterial(rawRepresentation: data)
    }

    func delete(id: UUID) throws {
        try vault.delete(account: id.uuidString, service: service)
    }
}

struct P256KeyMaterial {
    let rawRepresentation: Data
    init(rawRepresentation: Data) { self.rawRepresentation = rawRepresentation }
}
