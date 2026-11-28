import SwiftUI
import CryptoKit

struct CSRView: View {
    @State private var commonName = "Apple Development"
    @State private var requestPEM: String?
    @State private var keyID: UUID?
    @State private var errorMessage: String?
    @State private var savedMessage: String?
    private let keyStore = SigningKeyStore()

    var body: some View {
        Form {
            Section("Certificate identity") {
                TextField("Common name", text: $commonName)
                    .textInputAutocapitalization(.words)
                    .autocorrectionDisabled()
                Text("Use a descriptive name, such as your developer name or organization.")
                    .font(.footnote).foregroundStyle(.secondary)
            }

            Section {
                Button {
                    createRequest()
                } label: {
                    Label("Generate new key and CSR", systemImage: "key.horizontal")
                }
            } footer: {
                Text("Creates a new P-256 private key and PKCS#10 certificate signing request. The private key is stored in this iPhone's Keychain and is never included in the exported CSR.")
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
                }
                if let savedMessage {
                    Text(savedMessage).font(.footnote).foregroundStyle(.secondary)
                }
            }

            if let errorMessage {
                Section { Text(errorMessage).foregroundStyle(.red) }
            }
        }
        .navigationTitle("Generate CSR")
    }

    private func createRequest() {
        do {
            let result = try CertificateSigningRequest.generate(commonName: commonName)
            let id = UUID()
            try keyStore.save(result.privateKey, id: id)
            keyID = id
            requestPEM = result.pem
            savedMessage = "Private key saved securely on this device. Key reference: \(id.uuidString)"
            errorMessage = nil
        } catch {
            errorMessage = error.localizedDescription
            requestPEM = nil
        }
    }
}
