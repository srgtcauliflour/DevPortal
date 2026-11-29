import SwiftUI

struct P12ReceiveView: View {
    @StateObject private var identityStore = ImportedIdentityStore()
    @State private var host = ""
    @State private var port = ""
    @State private var oneTimeToken = ""
    @State private var tlsFingerprint = ""
    @State private var p12Password = ""
    @State private var isReceiving = false
    @State private var statusMessage: String?
    @State private var errorMessage: String?

    var body: some View {
        Form {
            Section {

                TextField("Desktop LAN IP address", text: $host)
                    .textInputAutocapitalization(.never)
                    .autocorrectionDisabled()
                TextField("Port", text: $port)
                    .keyboardType(.numberPad)
                TextField("32-character one-time token", text: $oneTimeToken)
                    .textInputAutocapitalization(.never)
                    .autocorrectionDisabled()
                TextField("TLS certificate SHA-256 fingerprint", text: $tlsFingerprint)
                    .textInputAutocapitalization(.never)
                    .autocorrectionDisabled()
            } header: {
                Text("Desktop connection")
            } footer: {
                Text("Copy these values from the desktop's one-time handoff panel. Verify the TLS fingerprint character-for-character before connecting.")
            }

            Section {
                SecureField("P12 password", text: $p12Password)
                    .textInputAutocapitalization(.never)
                    .autocorrectionDisabled()
                Text("This is the password you chose on the desktop. It is used only to validate the received P12 and is never saved.")
                    .font(.footnote)
                    .foregroundStyle(.secondary)
            } header: {
                Text("P12 identity password")
            }

            Section {
                Button {
                    Task { await receiveIdentity() }
                } label: {
                    if isReceiving {
                        HStack { ProgressView(); Text("Receiving and validating…") }
                    } else {
                        Label("Receive P12 from desktop", systemImage: "arrow.down.to.line")
                    }
                }
                .disabled(isReceiving || host.isEmpty || port.isEmpty || p12Password.isEmpty)
            } footer: {
                Text("The P12 is transferred directly over a pinned TLS 1.3 connection. DevPortal verifies the transfer digest, certificate fingerprint and P-256 key/certificate match before saving the original P12 in this iPhone's device-only Keychain.")
            }

            if let statusMessage {
                Section {
                    Label(statusMessage, systemImage: "checkmark.shield.fill")
                        .font(.footnote)
                } header: {
                    Text("Transfer status")
                }
            }
            if let errorMessage {
                Section { Text(errorMessage).foregroundStyle(.red) }
            }

            if !identityStore.records.isEmpty {
                Section("Imported identities") {
                    ForEach(identityStore.records) { record in
                        VStack(alignment: .leading, spacing: 4) {
                            Text(record.displayName).font(.headline)
                            Text("SHA-256: \(record.fingerprintSHA256)")
                                .font(.system(.caption2, design: .monospaced))
                                .textSelection(.enabled)
                        }
                    }
                }
            }
        }
        .navigationTitle("Receive P12")
    }

    @MainActor
    private func receiveIdentity() async {
        guard let numericPort = UInt16(port) else {
            errorMessage = "Enter a valid desktop port."
            return
        }
        isReceiving = true
        errorMessage = nil
        statusMessage = nil
        defer {
            isReceiving = false
            p12Password = ""
        }
        do {
            let received = try await P12HandoffClient.receive(
                host: host.trimmingCharacters(in: .whitespacesAndNewlines),
                port: numericPort,
                token: oneTimeToken.trimmingCharacters(in: .whitespacesAndNewlines),
                tlsFingerprintSHA256: tlsFingerprint.trimmingCharacters(in: .whitespacesAndNewlines)
            )
            let summary = try PKCS12IdentityImporter.validate(data: received.data, password: p12Password)
            guard summary.fingerprintSHA256.caseInsensitiveCompare(received.certificateFingerprintSHA256) == .orderedSame else {
                throw P12HandoffClient.HandoffError.digestMismatch
            }
            try identityStore.add(data: received.data, summary: summary)
            statusMessage = "Received, verified and saved \(summary.displayName) to this iPhone's device-only Keychain."
            oneTimeToken = ""
        } catch {
            errorMessage = error.localizedDescription
        }
    }
}
