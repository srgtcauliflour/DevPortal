import Foundation
import Combine

@MainActor
final class AccountStore: ObservableObject {
    @Published private(set) var connections: [AccountConnection] = []
    private let metadataKey = "devportal.account-connections.v1"
    private let vault = KeychainVault()

    init() { loadMetadata() }

    func add(label: String, issuerID: String, keyID: String, privateKey: Data) throws {
        let connection = AccountConnection(label: label, issuerID: issuerID, keyID: keyID)
        try vault.save(privateKey, account: connection.id.uuidString)
        connections.append(connection)
        persist()
    }

    func privateKey(for connection: AccountConnection) throws -> Data {
        try vault.load(account: connection.id.uuidString)
    }

    func remove(_ connection: AccountConnection) throws {
        try vault.delete(account: connection.id.uuidString)
        connections.removeAll { $0.id == connection.id }
        persist()
    }

    private func loadMetadata() {
        guard let data = UserDefaults.standard.data(forKey: metadataKey),
              let decoded = try? JSONDecoder().decode([AccountConnection].self, from: data) else { return }
        connections = decoded
    }

    private func persist() {
        guard let data = try? JSONEncoder().encode(connections) else { return }
        UserDefaults.standard.set(data, forKey: metadataKey)
    }
}
