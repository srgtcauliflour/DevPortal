import Foundation

/// Non-secret metadata only. The API private key is stored separately in Keychain.
struct AccountConnection: Identifiable, Codable, Hashable {
    let id: UUID
    var label: String
    var issuerID: String
    var keyID: String
    var teamName: String?
    var lastValidatedAt: Date?

    init(id: UUID = UUID(), label: String, issuerID: String, keyID: String,
         teamName: String? = nil, lastValidatedAt: Date? = nil) {
        self.id = id
        self.label = label
        self.issuerID = issuerID
        self.keyID = keyID
        self.teamName = teamName
        self.lastValidatedAt = lastValidatedAt
    }
}
