import Foundation
import Combine

struct IssuedCertificateRecord: Codable, Identifiable {
    let id: UUID
    let appleCertificateID: String
    let accountID: UUID
    let signingKeyID: UUID
    let certificateType: String
    let displayName: String
    let serialNumber: String?
    let expirationDate: Date?
    let createdAt: Date
}

/// Persists certificate metadata in preferences and public certificate bytes in Keychain.
/// No private key or API credential is written to preferences.
@MainActor
final class IssuedCertificateStore: ObservableObject {
    @Published private(set) var records: [IssuedCertificateRecord] = []
    private let metadataKey = "devportal.issued-certificates.v1"
    private let vault = KeychainVault()
    private let service = "com.devportal.issued-certificate"

    init() { load() }

    func add(_ certificate: IssuedAppleCertificate, accountID: UUID, signingKeyID: UUID) throws {
        let localID = UUID()
        try vault.save(certificate.certificateDER, account: localID.uuidString, service: service)
        let record = IssuedCertificateRecord(
            id: localID,
            appleCertificateID: certificate.id,
            accountID: accountID,
            signingKeyID: signingKeyID,
            certificateType: certificate.certificateType,
            displayName: certificate.displayName ?? certificate.certificateType,
            serialNumber: certificate.serialNumber,
            expirationDate: certificate.expirationDate,
            createdAt: Date()
        )
        records.insert(record, at: 0)
        persist()
    }

    func certificateDER(for record: IssuedCertificateRecord) throws -> Data {
        try vault.load(account: record.id.uuidString, service: service)
    }

    private func load() {
        guard let data = UserDefaults.standard.data(forKey: metadataKey),
              let decoded = try? JSONDecoder().decode([IssuedCertificateRecord].self, from: data) else { return }
        records = decoded
    }

    private func persist() {
        guard let data = try? JSONEncoder().encode(records) else { return }
        UserDefaults.standard.set(data, forKey: metadataKey)
    }
}
