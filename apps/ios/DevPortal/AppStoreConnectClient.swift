import Foundation
import CryptoKit

enum AppStoreConnectError: LocalizedError {
    case invalidPrivateKey
    case invalidResponse
    case invalidCSR
    case http(Int, String)

    var errorDescription: String? {
        switch self {
        case .invalidPrivateKey: return "The .p8 key could not be parsed. Check that this is the original App Store Connect API private key."
        case .invalidResponse: return "Apple returned an unexpected response."
        case .invalidCSR: return "The certificate request is not a valid PEM-encoded PKCS#10 request."
        case .http(let code, let message): return "Apple API error (HTTP \(code)): \(message)"
        }
    }
}

struct InventoryRecord: Identifiable {
    let id: String
    let title: String
    let detail: String
}

struct TeamInventory {
    var devices: [InventoryRecord] = []
    var certificates: [InventoryRecord] = []
    var profiles: [InventoryRecord] = []
    var bundleIDs: [InventoryRecord] = []
}

enum AppleCertificateType: String, CaseIterable, Identifiable {
    case iosDevelopment = "IOS_DEVELOPMENT"
    case iosDistribution = "IOS_DISTRIBUTION"

    var id: String { rawValue }
    var title: String {
        switch self {
        case .iosDevelopment: return "iOS Development"
        case .iosDistribution: return "iOS Distribution"
        }
    }
}

struct IssuedAppleCertificate {
    let id: String
    let certificateDER: Data
    let expirationDate: Date?
    let serialNumber: String?
    let displayName: String?
    let certificateType: String
}

struct AppStoreConnectClient {
    let connection: AccountConnection
    let privateKeyPEM: String

    private var token: String {
        get throws {
            let key: P256.Signing.PrivateKey
            do { key = try P256.Signing.PrivateKey(pemRepresentation: privateKeyPEM) }
            catch { throw AppStoreConnectError.invalidPrivateKey }

            let now = Int(Date().timeIntervalSince1970)
            let header = ["alg": "ES256", "kid": connection.keyID, "typ": "JWT"]
            let payload: [String: Any] = [
                "iss": connection.issuerID,
                "iat": now,
                "exp": now + 15 * 60,
                "aud": "appstoreconnect-v1"
            ]
            let headerPart = try Self.base64URL(JSONSerialization.data(withJSONObject: header))
            let payloadPart = try Self.base64URL(JSONSerialization.data(withJSONObject: payload))
            let signingInput = "\(headerPart).\(payloadPart)"
            let signature = try key.signature(for: Data(signingInput.utf8))
            let signaturePart = try Self.base64URL(signature.rawRepresentation)
            return "\(signingInput).\(signaturePart)"
        }
    }

    func fetchInventory() async throws -> TeamInventory {
        async let devices = fetchRecords(path: "/v1/devices?limit=200", titleKeys: ["name", "udid"], detailKeys: ["platform", "status", "deviceClass"])
        async let certificates = fetchRecords(path: "/v1/certificates?limit=200", titleKeys: ["displayName", "certificateType", "serialNumber"], detailKeys: ["expirationDate", "certificateType"])
        async let profiles = fetchRecords(path: "/v1/profiles?limit=200", titleKeys: ["name", "profileType"], detailKeys: ["expirationDate", "profileState"])
        async let bundleIDs = fetchRecords(path: "/v1/bundleIds?limit=200", titleKeys: ["name", "identifier"], detailKeys: ["identifier"])
        return try await TeamInventory(devices: devices, certificates: certificates, profiles: profiles, bundleIDs: bundleIDs)
    }

    /// Submits a locally generated PKCS#10 PEM request to the selected account/team.
    /// The matching private key remains on this device; only the CSR is sent to Apple.
    func createCertificate(csrPEM: String, type: AppleCertificateType) async throws -> IssuedAppleCertificate {
        guard Self.pemPayload(csrPEM, label: "CERTIFICATE REQUEST") != nil else {
            throw AppStoreConnectError.invalidCSR
        }
        let body: [String: Any] = [
            "data": [
                "type": "certificates",
                "attributes": [
                    "certificateType": type.rawValue,
                    // App Store Connect expects the PEM CSR text, not an additional
                    // base64 encoding of the already-base64 PEM payload.
                    "csrContent": csrPEM
                ]
            ]
        ]
        var request = URLRequest(url: URL(string: "https://api.appstoreconnect.apple.com/v1/certificates")!)
        request.httpMethod = "POST"
        request.setValue("Bearer \(try token)", forHTTPHeaderField: "Authorization")
        request.setValue("application/json", forHTTPHeaderField: "Content-Type")
        request.setValue("application/json", forHTTPHeaderField: "Accept")
        request.httpBody = try JSONSerialization.data(withJSONObject: body)

        let (data, response) = try await URLSession.shared.data(for: request)
        guard let http = response as? HTTPURLResponse else { throw AppStoreConnectError.invalidResponse }
        guard (200...299).contains(http.statusCode) else {
            throw AppStoreConnectError.http(http.statusCode, Self.appleErrorMessage(data))
        }
        guard let json = try JSONSerialization.jsonObject(with: data) as? [String: Any],
              let row = json["data"] as? [String: Any],
              let id = row["id"] as? String,
              let attrs = row["attributes"] as? [String: Any],
              let certificateContent = attrs["certificateContent"] as? String,
              let certificateDER = Data(base64Encoded: certificateContent) else {
            throw AppStoreConnectError.invalidResponse
        }
        let expirationDate = (attrs["expirationDate"] as? String).flatMap { ISO8601DateFormatter().date(from: $0) }
        return IssuedAppleCertificate(
            id: id,
            certificateDER: certificateDER,
            expirationDate: expirationDate,
            serialNumber: attrs["serialNumber"] as? String,
            displayName: attrs["displayName"] as? String,
            certificateType: attrs["certificateType"] as? String ?? type.rawValue
        )
    }


    func fetchProvisioningOptions() async throws -> ProvisioningOptions {
        async let bundleIDs = fetchSelectableRecords(path: "/v1/bundleIds?limit=200", type: "bundleIds",
                                                     titleKeys: ["name", "identifier"], detailKeys: ["identifier"])
        async let certificates = fetchSelectableRecords(path: "/v1/certificates?limit=200", type: "certificates",
                                                         titleKeys: ["displayName", "name", "certificateType"],
                                                         detailKeys: ["certificateType", "expirationDate"])
        async let devices = fetchSelectableRecords(path: "/v1/devices?limit=200", type: "devices",
                                                   titleKeys: ["name", "udid"], detailKeys: ["platform", "status"])
        return try await ProvisioningOptions(bundleIDs: bundleIDs, certificates: certificates, devices: devices)
    }

    /// Creates an iOS Development or Ad Hoc profile. This is a production-changing
    /// Apple API operation and is only called after the user taps Create.
    func createProvisioningProfile(name: String, type: ProvisioningProfileType,
                                   bundleID: String, certificateIDs: [String],
                                   deviceIDs: [String]) async throws -> CreatedProvisioningProfile {
        guard !name.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty,
              !bundleID.isEmpty, !certificateIDs.isEmpty else {
            throw AppStoreConnectError.invalidResponse
        }
        if type.requiresDevices && deviceIDs.isEmpty {
            throw AppStoreConnectError.http(400, "Select at least one registered device for this profile type.")
        }
        var relationships: [String: Any] = [
            "bundleId": ["data": ["type": "bundleIds", "id": bundleID]],
            "certificates": ["data": certificateIDs.map { ["type": "certificates", "id": $0] }]
        ]
        if type.requiresDevices {
            relationships["devices"] = ["data": deviceIDs.map { ["type": "devices", "id": $0] }]
        }
        let body: [String: Any] = [
            "data": [
                "type": "profiles",
                "attributes": ["name": name, "profileType": type.rawValue],
                "relationships": relationships
            ]
        ]
        let data = try await sendJSON(method: "POST", path: "/v1/profiles", body: body)
        guard let json = try JSONSerialization.jsonObject(with: data) as? [String: Any],
              let row = json["data"] as? [String: Any],
              let id = row["id"] as? String,
              let attrs = row["attributes"] as? [String: Any],
              let content = attrs["profileContent"] as? String,
              let profileData = Data(base64Encoded: content) else {
            throw AppStoreConnectError.invalidResponse
        }
        return CreatedProvisioningProfile(
            id: id,
            name: attrs["name"] as? String ?? name,
            uuid: attrs["uuid"] as? String,
            profileType: attrs["profileType"] as? String ?? type.rawValue,
            profileState: attrs["profileState"] as? String,
            expirationDate: (attrs["expirationDate"] as? String).flatMap { ISO8601DateFormatter().date(from: $0) },
            data: profileData
        )
    }

    func fetchCertificateDER(id: String) async throws -> Data {
        let path = "/v1/certificates/" + id
        var request = URLRequest(url: URL(string: "https://api.appstoreconnect.apple.com" + path)!)
        request.httpMethod = "GET"
        request.setValue("Bearer \\(try token)", forHTTPHeaderField: "Authorization")
        request.setValue("application/json", forHTTPHeaderField: "Accept")
        let (data, response) = try await URLSession.shared.data(for: request)
        guard let http = response as? HTTPURLResponse else { throw AppStoreConnectError.invalidResponse }
        guard (200...299).contains(http.statusCode) else {
            throw AppStoreConnectError.http(http.statusCode, Self.appleErrorMessage(data))
        }
        guard let json = try JSONSerialization.jsonObject(with: data) as? [String: Any],
              let row = json["data"] as? [String: Any],
              let attributes = row["attributes"] as? [String: Any],
              let content = attributes["certificateContent"] as? String,
              let der = Data(base64Encoded: content) else {
            throw AppStoreConnectError.invalidResponse
        }
        return der
    }

    private func fetchSelectableRecords(path: String, type: String, titleKeys: [String],
                                        detailKeys: [String]) async throws -> [ProvisioningResource] {
        var components = URLComponents(string: "https://api.appstoreconnect.apple.com" + path)!
        var result: [ProvisioningResource] = []
        var pageCount = 0
        repeat {
            guard let url = components.url else { throw AppStoreConnectError.invalidResponse }
            var request = URLRequest(url: url)
            request.httpMethod = "GET"
            request.setValue("Bearer \(try token)", forHTTPHeaderField: "Authorization")
            request.setValue("application/json", forHTTPHeaderField: "Accept")
            let (data, response) = try await URLSession.shared.data(for: request)
            guard let http = response as? HTTPURLResponse else { throw AppStoreConnectError.invalidResponse }
            guard (200...299).contains(http.statusCode) else {
                throw AppStoreConnectError.http(http.statusCode, Self.appleErrorMessage(data))
            }
            guard let json = try JSONSerialization.jsonObject(with: data) as? [String: Any] else {
                throw AppStoreConnectError.invalidResponse
            }
            if let rows = json["data"] as? [[String: Any]] {
                for row in rows {
                    guard let id = row["id"] as? String else { continue }
                    let attrs = row["attributes"] as? [String: Any] ?? [:]
                    let title = titleKeys.compactMap { attrs[$0] as? String }.first ?? "Unnamed resource"
                    let detail = detailKeys.compactMap { attrs[$0] as? String }.joined(separator: " · ")
                    let status = attrs["status"] as? String
                    result.append(ProvisioningResource(id: id, type: type, title: title,
                                                       detail: detail.isEmpty ? (status ?? "") : detail,
                                                       state: status ?? ""))
                }
            }
            pageCount += 1
            if let links = json["links"] as? [String: Any],
               let next = links["next"] as? String, pageCount < 20 {
                components = URLComponents(string: next) ?? components
            } else { break }
        } while true
        return result
    }

    private func sendJSON(method: String, path: String, body: [String: Any]) async throws -> Data {
        var request = URLRequest(url: URL(string: "https://api.appstoreconnect.apple.com" + path)!)
        request.httpMethod = method
        request.setValue("Bearer \(try token)", forHTTPHeaderField: "Authorization")
        request.setValue("application/json", forHTTPHeaderField: "Content-Type")
        request.setValue("application/json", forHTTPHeaderField: "Accept")
        request.httpBody = try JSONSerialization.data(withJSONObject: body)
        let (data, response) = try await URLSession.shared.data(for: request)
        guard let http = response as? HTTPURLResponse else { throw AppStoreConnectError.invalidResponse }
        guard (200...299).contains(http.statusCode) else {
            throw AppStoreConnectError.http(http.statusCode, Self.appleErrorMessage(data))
        }
        return data
    }

    private func fetchRecords(path: String, titleKeys: [String], detailKeys: [String]) async throws -> [InventoryRecord] {
        var components = URLComponents(string: "https://api.appstoreconnect.apple.com" + path)!
        var all: [InventoryRecord] = []
        var pageCount = 0
        repeat {
            guard let url = components.url else { throw AppStoreConnectError.invalidResponse }
            var request = URLRequest(url: url)
            request.httpMethod = "GET"
            request.setValue("Bearer \(try token)", forHTTPHeaderField: "Authorization")
            request.setValue("application/json", forHTTPHeaderField: "Accept")
            let (data, response) = try await URLSession.shared.data(for: request)
            guard let http = response as? HTTPURLResponse else { throw AppStoreConnectError.invalidResponse }
            guard (200...299).contains(http.statusCode) else {
                throw AppStoreConnectError.http(http.statusCode, Self.appleErrorMessage(data))
            }
            guard let json = try JSONSerialization.jsonObject(with: data) as? [String: Any] else {
                throw AppStoreConnectError.invalidResponse
            }
            if let rows = json["data"] as? [[String: Any]] {
                all.append(contentsOf: rows.map { row in
                    let attrs = row["attributes"] as? [String: Any] ?? [:]
                    let title = titleKeys.compactMap { attrs[$0] as? String }.first ?? "Unnamed resource"
                    let detail = detailKeys.compactMap { attrs[$0] as? String }.joined(separator: " · ")
                    return InventoryRecord(id: row["id"] as? String ?? UUID().uuidString,
                                            title: title,
                                            detail: detail.isEmpty ? "No additional details" : detail)
                })
            }
            pageCount += 1
            if let links = json["links"] as? [String: Any],
               let next = links["next"] as? String,
               pageCount < 20 {
                components = URLComponents(string: next) ?? components
            } else {
                break
            }
        } while true
        return all
    }

    private static func pemPayload(_ pem: String, label: String) -> Data? {
        let begin = "-----BEGIN \(label)-----"
        let end = "-----END \(label)-----"
        guard let start = pem.range(of: begin),
              let finish = pem.range(of: end, range: start.upperBound..<pem.endIndex) else { return nil }
        let payload = pem[start.upperBound..<finish.lowerBound].filter { !$0.isWhitespace }
        return Data(base64Encoded: String(payload))
    }

    private static func appleErrorMessage(_ data: Data) -> String {
        guard let json = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
              let errors = json["errors"] as? [[String: Any]] else {
            return "Request failed. Check API key permissions and team access."
        }
        return errors.compactMap { $0["detail"] as? String }.joined(separator: " ")
    }

    private static func base64URL(_ data: Data) throws -> String {
        data.base64EncodedString()
            .replacingOccurrences(of: "+", with: "-")
            .replacingOccurrences(of: "/", with: "_")
            .replacingOccurrences(of: "=", with: "")
    }
}
