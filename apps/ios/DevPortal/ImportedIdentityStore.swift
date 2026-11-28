import Foundation
import Combine

struct ImportedIdentityRecord: Codable, Identifiable {
    let id: UUID
    let displayName: String
    let fingerprintSHA256: String
    let importedAt: Date
}

/// Stores the original password-protected P12 in this device's Keychain.
/// The password is deliberately never persisted.
@MainActor
final class ImportedIdentityStore: ObservableObject {
    @Published private(set) var records: [ImportedIdentityRecord] = []
    private let metadataKey = "devportal.imported-identities.v1"
    private let vault = KeychainVault()
    private let service = "com.devportal.imported-p12"

    init() { load() }

    func add(data: Data, summary: PKCS12IdentitySummary) throws {
        let id = UUID()
        try vault.save(data, account: id.uuidString, service: service)
        records.insert(
            ImportedIdentityRecord(
                id: id,
                displayName: summary.displayName,
                fingerprintSHA256: summary.fingerprintSHA256,
                importedAt: Date()
            ),
            at: 0
        )
        persist()
    }

    func p12Data(for record: ImportedIdentityRecord) throws -> Data {
        try vault.load(account: record.id.uuidString, service: service)
    }

    func delete(_ record: ImportedIdentityRecord) throws {
        try vault.delete(account: record.id.uuidString, service: service)
        records.removeAll { $0.id == record.id }
        persist()
    }

    private func load() {
        guard let data = UserDefaults.standard.data(forKey: metadataKey),
              let decoded = try? JSONDecoder().decode([ImportedIdentityRecord].self, from: data) else { return }
        records = decoded
    }

    private func persist() {
        guard let data = try? JSONEncoder().encode(records) else { return }
        UserDefaults.standard.set(data, forKey: metadataKey)
    }
}
