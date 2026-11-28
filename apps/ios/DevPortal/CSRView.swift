import SwiftUI
import CryptoKit
import UniformTypeIdentifiers

struct CSRView: View {
    @EnvironmentObject private var accountStore: AccountStore
    @StateObject private var certificateStore = IssuedCertificateStore()
    @StateObject private var importedIdentityStore = ImportedIdentityStore()
    @State private var commonName = "Apple Development"
    @State private var requestPEM: String?
    @State private var keyID: UUID?
    @State private var selectedAccountID: UUID?
    @State private var certificateType: AppleCertificateType = .iosDevelopment
    @State private var isIssuing = false
    @State private var isImporting = false
    @State private var showingP12Picker = false
    @State private var p12Password = ""
    @State private var errorMessage: String?
    @State private var savedMessage: String?
    private let keyStore = SigningKeyStore()

    private var selectedConnection: AccountConnection? {
        accountStore.connections.first { $0.id == selectedAccountID }
    }

    var body: some View {
        Form {
            Section("Certificate identity") {
                TextField("Common name", text: $commonName)
                    .textInputAutocapitalization(.words)
                    .autocorrectionDisabled()
                Text("Use a descriptive name, such as your developer name or organization.")
                    .font(.footnote).foregroundStyle(.secondary)
            }

            Section("Apple Developer account") {
                if accountStore.connections.isEmpty {
                    Text("Add an App Store Connect API account before requesting a certificate.")
                        .foregroundStyle(.secondary)
                } else {
                    Picker("Account / team", selection: $selectedAccountID) {
                        ForEach(accountStore.connections) { connection in
                            Text(connection.label).tag(Optional(connection.id))
                        }
                    }
                    Picker("Certificate type", selection: $certificateType) {
                        ForEach(AppleCertificateType.allCases) { type in
                            Text(type.title).tag(type)
                        }
                    }
                }
            }

            Section {
                Button {
                    createRequest()
                } label: {
                    Label("Generate new key and CSR", systemImage: "key.horizontal")
                }
            } footer: {
                Text("Creates a new P-256 software private key and PKCS#10 request. The private key stays in this iPhone's Keychain.")
            }

            if let requestPEM {
                Section("Certificate Signing Request") {
                    ShareLink(item: requestPEM, subject: Text("DevPortal Certificate Signing Request"),
                              preview: SharePreview("certificate-request.csr")) {
                        Label("Export CSR", systemImage: "square.and.arrow.up")
                    }
                    Text(requestPEM)
                        .font(.system(.caption2, design: .monospaced))
                        .textSelection(.enabled)
                        .lineLimit(8)
                    Button {
                        Task { await issueCertificate() }
                    } label: {
                        if isIssuing {
                            HStack { ProgressView(); Text("Requesting from Apple…") }
                        } else {
                            Label("Request certificate from Apple", systemImage: "checkmark.seal")
                        }
                    }
                    .disabled(isIssuing || selectedConnection == nil || keyID == nil)
                }
                if let savedMessage {
                    Section("Key and certificate status") {
                        Label(savedMessage, systemImage: "checkmark.shield")
                            .font(.footnote)
                    }
                }
            }

            Section("Import an existing P12 identity") {
                SecureField("P12 password", text: $p12Password)
                    .textInputAutocapitalization(.never)
                    .autocorrectionDisabled()
                Button {
                    showingP12Picker = true
                } label: {
                    if isImporting {
                        HStack { ProgressView(); Text("Validating identity…") }
                    } else {
                        Label("Choose P12 file and import", systemImage: "square.and.arrow.down")
                    }
                }
                .disabled(isImporting || p12Password.isEmpty)
                Text("DevPortal validates that the P-256 private key matches its certificate, then stores the original password-protected P12 in this iPhone's Keychain. The password itself is never saved.")
                    .font(.footnote).foregroundStyle(.secondary)
                ForEach(importedIdentityStore.records) { record in
                    VStack(alignment: .leading, spacing: 4) {
                        Text(record.displayName).font(.headline)
                        Text("SHA-256: \(record.fingerprintSHA256)")
                            .font(.system(.caption2, design: .monospaced))
                            .textSelection(.enabled)
                        Text("Imported \(record.importedAt.formatted(date: .abbreviated, time: .shortened))")
                            .font(.caption2).foregroundStyle(.secondary)
                        Button(role: .destructive) {
                            do { try importedIdentityStore.delete(record) }
                            catch { errorMessage = error.localizedDescription }
                        } label: {
                            Label("Delete imported identity", systemImage: "trash")
                        }
                    }
                }
            }

            if !certificateStore.records.isEmpty {
                Section("Issued certificates on this device") {
                    ForEach(certificateStore.records) { record in
                        VStack(alignment: .leading, spacing: 4) {
                            Text(record.displayName).font(.headline)
                            Text(record.certificateType).font(.caption)
                            Text("Apple ID: \(record.appleCertificateID)").font(.caption2).foregroundStyle(.secondary)
                            if let expiry = record.expirationDate {
                                Text("Expires \(expiry.formatted(date: .abbreviated, time: .omitted))")
                                    .font(.caption2).foregroundStyle(.secondary)
                            }
                        }
                    }
                }
            }

            if let errorMessage {
                Section { Text(errorMessage).foregroundStyle(.red) }
            }
        }
        .navigationTitle("Certificate & Key Toolkit")
        .onAppear {
            if selectedAccountID == nil { selectedAccountID = accountStore.connections.first?.id }
        }
        .fileImporter(
            isPresented: $showingP12Picker,
            allowedContentTypes: [.data],
            allowsMultipleSelection: false
        ) { result in
            switch result {
            case .success(let urls):
                guard let url = urls.first else { return }
                Task { await importP12(from: url) }
            case .failure(let error):
                errorMessage = error.localizedDescription
            }
        }
    }

    private func createRequest() {
        do {
            let result = try CertificateSigningRequest.generate(commonName: commonName)
            let id = UUID()
            try keyStore.save(result.privateKey, id: id)
            keyID = id
            requestPEM = result.pem
            savedMessage = "Private key saved in this device's Keychain. Certificate not yet issued."
            errorMessage = nil
        } catch {
            errorMessage = error.localizedDescription
            requestPEM = nil
        }
    }

    @MainActor
    private func importP12(from url: URL) async {
        isImporting = true
        errorMessage = nil
        defer {
            isImporting = false
            p12Password = ""
        }
        let accessed = url.startAccessingSecurityScopedResource()
        defer { if accessed { url.stopAccessingSecurityScopedResource() } }
        do {
            let data = try Data(contentsOf: url)
            let summary = try PKCS12IdentityImporter.validate(data: data, password: p12Password)
            try importedIdentityStore.add(data: data, summary: summary)
            savedMessage = "P12 identity validated and stored securely on this iPhone."
        } catch {
            errorMessage = error.localizedDescription
        }
    }

    @MainActor
    private func issueCertificate() async {
        guard let connection = selectedConnection, let requestPEM, let keyID else { return }
        isIssuing = true
        errorMessage = nil
        defer { isIssuing = false }
        do {
            let apiKeyData = try accountStore.privateKey(for: connection)
            guard let apiKeyPEM = String(data: apiKeyData, encoding: .utf8) else {
                throw AppStoreConnectError.invalidPrivateKey
            }
            let client = AppStoreConnectClient(connection: connection, privateKeyPEM: apiKeyPEM)
            let issued = try await client.createCertificate(csrPEM: requestPEM, type: certificateType)
            let localKey = try keyStore.load(id: keyID)
            try CertificateKeyMatcher.verify(certificateDER: issued.certificateDER,
                                              privateKeyRaw: localKey.rawRepresentation)
            try certificateStore.add(issued, accountID: connection.id, signingKeyID: keyID)
            savedMessage = "Apple issued the certificate and its public key matches the private key stored on this iPhone."
        } catch {
            errorMessage = error.localizedDescription
        }
    }
}
