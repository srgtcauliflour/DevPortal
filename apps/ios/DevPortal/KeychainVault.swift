import Foundation
import Security

enum KeychainVaultError: Error {
    case unexpectedStatus(OSStatus)
    case missingItem
}

/// Minimal generic-password Keychain adapter. Production use must add migration,
/// access-control policy and re-authentication for sensitive exports.
struct KeychainVault {
    func save(_ data: Data, account: String, service: String = "com.devportal.api-key") throws {
        let identity: [String: Any] = [
            kSecClass as String: kSecClassGenericPassword,
            kSecAttrService as String: service,
            kSecAttrAccount as String: account
        ]
        SecItemDelete(identity as CFDictionary)
        var item = identity
        item[kSecValueData as String] = data
        item[kSecAttrAccessible as String] = kSecAttrAccessibleWhenUnlockedThisDeviceOnly
        let status = SecItemAdd(item as CFDictionary, nil)
        guard status == errSecSuccess else { throw KeychainVaultError.unexpectedStatus(status) }
    }

    func load(account: String, service: String = "com.devportal.api-key") throws -> Data {
        let query: [String: Any] = [
            kSecClass as String: kSecClassGenericPassword,
            kSecAttrService as String: service,
            kSecAttrAccount as String: account,
            kSecReturnData as String: true,
            kSecMatchLimit as String: kSecMatchLimitOne
        ]
        var result: CFTypeRef?
        let status = SecItemCopyMatching(query as CFDictionary, &result)
        guard status == errSecSuccess, let data = result as? Data else {
            if status == errSecItemNotFound { throw KeychainVaultError.missingItem }
            throw KeychainVaultError.unexpectedStatus(status)
        }
        return data
    }

    func delete(account: String, service: String = "com.devportal.api-key") throws {
        let query: [String: Any] = [
            kSecClass as String: kSecClassGenericPassword,
            kSecAttrService as String: service,
            kSecAttrAccount as String: account
        ]
        let status = SecItemDelete(query as CFDictionary)
        guard status == errSecSuccess || status == errSecItemNotFound else {
            throw KeychainVaultError.unexpectedStatus(status)
        }
    }
}
