import Foundation
import Combine

struct ProvisioningProfileRecord: Codable, Identifiable {
    let id: UUID
    let appleProfileID: String
    let accountID: UUID
    let name: String
    let profileType: String
    let profileUUID: String?
    let bundleID: String
    let bundleIdentifier: String
    let certificateIDs: [String]
    let deviceIDs: [String]
    let expirationDate: Date?
    let createdAt: Date
}

/// Stores profile metadata in preferences and the signed profile bytes in device-only Keychain.
@MainActor
final class ProvisioningProfileStore: ObservableObject {
    @Published private(set) var records: [ProvisioningProfileRecord] = []
    private let metadataKey = "devportal.provisioning-profiles.v1"
    private let vault = KeychainVault()
    private let service = "com.devportal.provisioning-profile"

    init() { load() }

    func add(_ profile: CreatedProvisioningProfile, accountID: UUID, bundleID: String,
             certificateIDs: [String], deviceIDs: [String]) throws {
        let localID = UUID()
        try vault.save(profile.data, account: localID.uuidString, service: service)
        let record = ProvisioningProfileRecord(
            id: localID, appleProfileID: profile.id, accountID: accountID,
            name: profile.name, profileType: profile.profileType, profileUUID: profile.uuid,
            bundleID: bundleID, bundleIdentifier: bundleIdentifier,
            certificateIDs: certificateIDs, deviceIDs: deviceIDs,
            expirationDate: profile.expirationDate, createdAt: Date()
        )
        records.insert(record, at: 0)
        persist()
    }

    func data(for record: ProvisioningProfileRecord) throws -> Data {
        try vault.load(account: record.id.uuidString, service: service)
    }

    func delete(_ record: ProvisioningProfileRecord) throws {
        try vault.delete(account: record.id.uuidString, service: service)
        records.removeAll { $0.id == record.id }
        persist()
    }

    private func load() {
        guard let data = UserDefaults.standard.data(forKey: metadataKey),
              let decoded = try? JSONDecoder().decode([ProvisioningProfileRecord].self, from: data) else { return }
        records = decoded
    }

    private func persist() {
        guard let data = try? JSONEncoder().encode(records) else { return }
        UserDefaults.standard.set(data, forKey: metadataKey)
    }
}
