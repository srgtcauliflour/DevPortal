import SwiftUI
import CryptoKit

private struct SigningPackageManifest: Codable {
    let formatVersion: Int
    let generatedAt: Date
    let profileName: String
    let profileType: String
    let profileUUID: String?
    let bundleIdentifier: String
    let expiresAt: Date?
    let certificateSHA256: String
    let appleCertificateID: String
    let registeredDeviceCount: Int
    let identityFilename: String
    let profileFilename: String
}

struct SigningPackageView: View {
    @EnvironmentObject private var accountStore: AccountStore
    @StateObject private var identityStore = ImportedIdentityStore()
    @StateObject private var profileStore = ProvisioningProfileStore()
    @State private var selectedIdentityID = ""
    @State private var selectedProfileID = ""
    @State private var packageData: Data?
    @State private var packageFilename = "DevPortal-Signing-Package.zip"
    @State private var errorMessage: String?
    @State private var statusMessage: String?

    private var selectedIdentity: ImportedIdentityRecord? {
        identityStore.records.first { $0.id.uuidString == selectedIdentityID }
    }
    private var selectedProfile: ProvisioningProfileRecord? {
        profileStore.records.first { $0.id.uuidString == selectedProfileID }
    }

    var body: some View {
        Form {
            Section("Signing identity") {
                if identityStore.records.isEmpty {
                    Text("Import a password-protected P12 identity in Certificate & Key Toolkit first.")
                        .foregroundStyle(.secondary)
                } else {
                    Picker("P12 identity", selection: $selectedIdentityID) {
                        Text("Choose identity").tag("")
                        ForEach(identityStore.records) { record in
                            Text(record.displayName).tag(record.id.uuidString)
                        }
                    }
                    if let identity = selectedIdentity {
                        Text("SHA-256: " + identity.fingerprintSHA256)
                            .font(.caption2.monospaced()).textSelection(.enabled)
                    }
                }
            }

            Section("Provisioning profile") {
                if profileStore.records.isEmpty {
                    Text("Create a Development or Ad Hoc profile first.")
                        .foregroundStyle(.secondary)
                } else {
                    Picker("Profile", selection: $selectedProfileID) {
                        Text("Choose profile").tag("")
                        ForEach(profileStore.records) { record in
                            Text(record.name + " · " + record.bundleIdentifier).tag(record.id.uuidString)
                        }
                    }
                    if let profile = selectedProfile {
                        Text(profile.profileType + " · " + profile.deviceIDs.count.description + " registered devices")
                            .font(.caption).foregroundStyle(.secondary)
                        if let expiry = profile.expirationDate {
                            Text("Expires " + expiry.formatted(date: .long, time: .omitted))
                                .font(.caption).foregroundColor(expiry > Date() ? Color.gray : Color.red)
                        }
                    }
                }
            }

            Section {
                Button {
                    Task { await buildPackage() }
                } label: {
                    Label("Validate and build ZIP package", systemImage: "shippingbox")
                }
                .disabled(selectedIdentity == nil || selectedProfile == nil)
                Text("The ZIP contains the original password-protected P12, the signed provisioning profile and a manifest. DevPortal never adds or stores the P12 password.")
                    .font(.footnote).foregroundStyle(.secondary)
            }

            if let packageData {
                Section("Ready to export") {
                    Label(packageFilename, systemImage: "checkmark.seal")
                    Text(ByteCountFormatter.string(fromByteCount: Int64(packageData.count), countStyle: .file))
                        .font(.caption).foregroundStyle(.secondary)
                    ShareLink(item: packageData, preview: SharePreview(packageFilename)) {
                        Label("Export signing package", systemImage: "square.and.arrow.up")
                    }
                }
            }
            if let statusMessage {
                Section { Text(statusMessage).font(.footnote).foregroundStyle(.secondary) }
            }
            if let errorMessage {
                Section("Validation") { Text(errorMessage).font(.footnote).foregroundStyle(.red) }
            }
        }
        .navigationTitle("Signing Package")
        .onAppear {
            if selectedIdentityID.isEmpty { selectedIdentityID = identityStore.records.first?.id.uuidString ?? "" }
            if selectedProfileID.isEmpty { selectedProfileID = profileStore.records.first?.id.uuidString ?? "" }
        }
        .onChange(of: selectedIdentityID) { _, _ in packageData = nil }
        .onChange(of: selectedProfileID) { _, _ in packageData = nil }
    }

    @MainActor
    private func buildPackage() async {
        guard let identity = selectedIdentity, let profile = selectedProfile else { return }
        errorMessage = nil
        statusMessage = nil
        packageData = nil

        do {
            if let expiry = profile.expirationDate, expiry <= Date() {
                throw PackageValidationError.expiredProfile
            }
            guard !profile.deviceIDs.isEmpty else { throw PackageValidationError.noDevices }

            guard let connection = accountStore.connections.first(where: { $0.id == profile.accountID }) else {
                throw PackageValidationError.accountUnavailable
            }
            let apiKeyData = try accountStore.privateKey(for: connection)
            guard let apiKeyPEM = String(data: apiKeyData, encoding: .utf8) else {
                throw AppStoreConnectError.invalidPrivateKey
            }
            let client = AppStoreConnectClient(connection: connection, privateKeyPEM: apiKeyPEM)
            var matchingCertificateID: String?
            for certificateID in profile.certificateIDs {
                let der = try await client.fetchCertificateDER(id: certificateID)
                let fingerprint = SHA256.hash(data: der).map { String(format: "%02x", $0) }.joined()
                if fingerprint.caseInsensitiveCompare(identity.fingerprintSHA256) == .orderedSame {
                    matchingCertificateID = certificateID
                    break
                }
            }
            guard let matchingCertificateID else {
                throw PackageValidationError.identityDoesNotMatchProfile
            }

            let p12 = try identityStore.p12Data(for: identity)
            let mobileProvision = try profileStore.data(for: profile)
            let identityName = "SigningIdentity.p12"
            let profileName = "embedded.mobileprovision"
            let manifest = SigningPackageManifest(
                formatVersion: 1,
                generatedAt: Date(),
                profileName: profile.name,
                profileType: profile.profileType,
                profileUUID: profile.profileUUID,
                bundleIdentifier: profile.bundleIdentifier,
                expiresAt: profile.expirationDate,
                certificateSHA256: identity.fingerprintSHA256,
                appleCertificateID: matchingCertificateID,
                registeredDeviceCount: profile.deviceIDs.count,
                identityFilename: identityName,
                profileFilename: profileName
            )
            let encoder = JSONEncoder()
            encoder.outputFormatting = [.prettyPrinted, .sortedKeys]
            encoder.dateEncodingStrategy = .iso8601
            let manifestData = try encoder.encode(manifest)
            packageData = try ZIPArchiveBuilder.build(entries: [
                .init(name: identityName, data: p12),
                .init(name: profileName, data: mobileProvision),
                .init(name: "manifest.json", data: manifestData)
            ])
            let safeName = profile.name.map { $0.isLetter || $0.isNumber || $0 == "-" || $0 == "_" ? $0 : "-" }
            packageFilename = String(safeName) + "-Signing-Package.zip"
            statusMessage = "Identity fingerprint matches a certificate selected for this profile. The profile is unexpired and has registered devices."
        } catch {
            errorMessage = error.localizedDescription
        }
    }
}

private enum PackageValidationError: LocalizedError {
    case expiredProfile
    case noDevices
    case identityDoesNotMatchProfile
    case accountUnavailable

    var errorDescription: String? {
        switch self {
        case .expiredProfile: return "This provisioning profile has expired. Create a new profile before packaging."
        case .noDevices: return "This profile has no registered devices associated with it."
        case .identityDoesNotMatchProfile: return "The imported P12 certificate does not match any Apple certificate selected for this provisioning profile. No package was created."
        case .accountUnavailable: return "The Apple Developer account used to create this profile is no longer connected. Re-add that account to validate the signing identity."
        }
    }
}
