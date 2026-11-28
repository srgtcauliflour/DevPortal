import Foundation
import CryptoKit

enum AppStoreConnectError: LocalizedError {
    case invalidPrivateKey
    case invalidResponse
    case http(Int, String)

    var errorDescription: String? {
        switch self {
        case .invalidPrivateKey: return "The .p8 key could not be parsed. Check that this is the original App Store Connect API private key."
        case .invalidResponse: return "Apple returned an unexpected response."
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
        async let bundleIDs = fetchRecords(path: "/v1/bundleIds?limit=200", titleKeys: ["name", "identifier"], detailKeys: ["identifier", "platform"])
        return try await TeamInventory(devices: devices, certificates: certificates, profiles: profiles, bundleIDs: bundleIDs)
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
