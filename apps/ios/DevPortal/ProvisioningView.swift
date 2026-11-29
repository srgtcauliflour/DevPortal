
import SwiftUI

struct ProvisioningView: View {
    @EnvironmentObject private var accountStore: AccountStore
    @StateObject private var profileStore = ProvisioningProfileStore()
    @State private var selectedAccountID: UUID?
    @State private var options = ProvisioningOptions(bundleIDs: [], certificates: [], devices: [])
    @State private var selectedBundleID = ""
    @State private var selectedCertificateIDs: Set<String> = []
    @State private var selectedDeviceIDs: Set<String> = []
    @State private var profileType: ProvisioningProfileType = .development
    @State private var profileName = "DevPortal Development"
    @State private var createdProfile: CreatedProvisioningProfile?
    @State private var isLoading = false
    @State private var isCreating = false
    @State private var errorMessage: String?
    @State private var infoMessage: String?

    private var selectedConnection: AccountConnection? {
        accountStore.connections.first { $0.id == selectedAccountID }
    }
    private var eligibleCertificates: [ProvisioningResource] {
        options.certificates.filter { $0.detail.contains(profileType.requiredCertificateType) }
    }
    private var activeDevices: [ProvisioningResource] {
        options.devices.filter { $0.state == "ENABLED" || $0.state.isEmpty }
    }

    var body: some View {
        Form {
            Section("Apple Developer account") {
                if accountStore.connections.isEmpty {
                    Text("Add an App Store Connect API account first.").foregroundStyle(.secondary)
                } else {
                    Picker("Account / team", selection: $selectedAccountID) {
                        ForEach(accountStore.connections) { connection in
                            Text(connection.label).tag(Optional(connection.id))
                        }
                    }
                    Button {
                        Task { await loadOptions() }
                    } label: {
                        if isLoading { ProgressView() }
                        else { Label("Load signing resources", systemImage: "arrow.clockwise") }
                    }.disabled(isLoading || selectedAccountID == nil)
                }
            }

            Section("Profile details") {
                TextField("Profile name", text: $profileName)
                Picker("Profile type", selection: $profileType) {
                    ForEach(ProvisioningProfileType.allCases) { type in
                        Text(type.title).tag(type)
                    }
                }
                Picker("App ID", selection: $selectedBundleID) {
                    Text("Choose an App ID").tag("")
                    ForEach(options.bundleIDs) { item in
                        Text(item.title + " · " + item.detail).tag(item.id)
                    }
                }
            }

            Section("Signing certificate") {
                if eligibleCertificates.isEmpty {
                    Text("Load resources and ensure the account has a matching \\(profileType.requiredCertificateType) certificate.")
                        .font(.footnote).foregroundStyle(.secondary)
                }
                ForEach(eligibleCertificates) { certificate in
                    Toggle(isOn: Binding(
                        get: { selectedCertificateIDs.contains(certificate.id) },
                        set: { enabled in
                            if enabled { selectedCertificateIDs = [certificate.id] }
                            else { selectedCertificateIDs.remove(certificate.id) }
                        }
                    )) {
                        VStack(alignment: .leading) {
                            Text(certificate.title)
                            Text(certificate.detail).font(.caption).foregroundStyle(.secondary)
                        }
                    }
                }
            }

            Section("Registered devices") {
                Text("Select the devices allowed to install this profile. Only enabled devices are shown.")
                    .font(.footnote).foregroundStyle(.secondary)
                ForEach(activeDevices) { device in
                    Toggle(isOn: Binding(
                        get: { selectedDeviceIDs.contains(device.id) },
                        set: { enabled in
                            if enabled { selectedDeviceIDs.insert(device.id) }
                            else { selectedDeviceIDs.remove(device.id) }
                        }
                    )) {
                        VStack(alignment: .leading) {
                            Text(device.title)
                            Text(device.detail).font(.caption).foregroundStyle(.secondary)
                        }
                    }
                }
            }

            Section {
                Button {
                    Task { await createProfile() }
                } label: {
                    if isCreating { HStack { ProgressView(); Text("Creating with Apple…") } }
                    else { Label("Create provisioning profile", systemImage: "doc.badge.plus") }
                }
                .disabled(isCreating || selectedConnection == nil || profileName.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
                          || selectedBundleID.isEmpty || selectedCertificateIDs.isEmpty || selectedDeviceIDs.isEmpty)
            } footer: {
                Text("This sends a profile-creation request to Apple and changes your Developer account. Review the selected App ID, certificate and devices before creating.")
            }

            if let createdProfile {
                Section("Created profile") {
                    Label(createdProfile.name, systemImage: "checkmark.seal")
                    if let uuid = createdProfile.uuid {
                        Text("UUID: \\(uuid)").font(.caption.monospaced()).textSelection(.enabled)
                    }
                    if let expiry = createdProfile.expirationDate {
                        Text("Expires \\(expiry.formatted(date: .long, time: .omitted))").font(.caption)
                    }
                    ShareLink(item: createdProfile.data,
                              preview: SharePreview(createdProfile.name + ".mobileprovision")) {
                        Label("Export .mobileprovision", systemImage: "square.and.arrow.up")
                    }
                }
            }
            if !profileStore.records.isEmpty {
                Section("Saved provisioning profiles") {
                    ForEach(profileStore.records) { record in
                        VStack(alignment: .leading, spacing: 5) {
                            Text(record.name).font(.headline)
                            Text(record.profileType + " · " + record.bundleID)
                                .font(.caption).foregroundStyle(.secondary)
                            if let expiry = record.expirationDate {
                                Text("Expires \\(expiry.formatted(date: .abbreviated, time: .omitted))")
                                    .font(.caption2).foregroundStyle(.secondary)
                            }
                            HStack {
                                ShareLink(item: profileData(for: record),
                                          preview: SharePreview(record.name + ".mobileprovision")) {
                                    Label("Export", systemImage: "square.and.arrow.up")
                                }
                                Spacer()
                                Button(role: .destructive) {
                                    do { try profileStore.delete(record) }
                                    catch { errorMessage = error.localizedDescription }
                                } label: { Label("Delete", systemImage: "trash") }
                            }.font(.footnote)
                        }
                    }
                }
            }
            if let infoMessage {
                Section { Text(infoMessage).font(.footnote).foregroundStyle(.secondary) }
            }
            if let errorMessage {
                Section("Apple API response") { Text(errorMessage).font(.footnote).foregroundStyle(.red) }
            }
        }
        .navigationTitle("Provisioning Profiles")
        .onAppear { if selectedAccountID == nil { selectedAccountID = accountStore.connections.first?.id } }
        .onChange(of: profileType) { _, _ in
            selectedCertificateIDs.removeAll()
        }
    }

    private func profileData(for record: ProvisioningProfileRecord) -> Data {
        (try? profileStore.data(for: record)) ?? Data()
    }

    @MainActor
    private func loadOptions() async {
        guard let connection = selectedConnection else { return }
        isLoading = true
        errorMessage = nil
        defer { isLoading = false }
        do {
            let keyData = try accountStore.privateKey(for: connection)
            guard let pem = String(data: keyData, encoding: .utf8) else {
                throw AppStoreConnectError.invalidPrivateKey
            }
            options = try await AppStoreConnectClient(connection: connection, privateKeyPEM: pem).fetchProvisioningOptions()
            selectedBundleID = options.bundleIDs.first?.id ?? ""
            selectedCertificateIDs.removeAll()
            selectedDeviceIDs.removeAll()
            infoMessage = "Loaded \\(options.bundleIDs.count) App IDs, \\(options.certificates.count) certificates and \\(options.devices.count) devices."
        } catch { errorMessage = error.localizedDescription }
    }

    @MainActor
    private func createProfile() async {
        guard let connection = selectedConnection else { return }
        isCreating = true
        errorMessage = nil
        defer { isCreating = false }
        do {
            let keyData = try accountStore.privateKey(for: connection)
            guard let pem = String(data: keyData, encoding: .utf8) else {
                throw AppStoreConnectError.invalidPrivateKey
            }
            let profile = try await AppStoreConnectClient(connection: connection, privateKeyPEM: pem)
                .createProvisioningProfile(name: profileName, type: profileType, bundleID: selectedBundleID,
                                            certificateIDs: Array(selectedCertificateIDs),
                                            deviceIDs: Array(selectedDeviceIDs))
            createdProfile = profile
            try profileStore.add(profile, accountID: connection.id, bundleID: selectedBundleID,
                                 bundleIdentifier: options.bundleIDs.first(where: { $0.id == selectedBundleID })?.detail ?? selectedBundleID,
                                 certificateIDs: Array(selectedCertificateIDs),
                                 deviceIDs: Array(selectedDeviceIDs))
            infoMessage = "Apple created the profile and DevPortal saved its signed data securely on this iPhone."
        } catch {
            errorMessage = error.localizedDescription
        }
    }
}
