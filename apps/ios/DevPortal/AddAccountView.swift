import SwiftUI
import UniformTypeIdentifiers
import CryptoKit

struct AddAccountView: View {
    @Environment(\.dismiss) private var dismiss
    @EnvironmentObject private var store: AccountStore
    @State private var label = ""
    @State private var issuerID = ""
    @State private var keyID = ""
    @State private var selectedKey: Data?
    @State private var selectedFileName = ""
    @State private var showingImporter = false
    @State private var errorMessage: String?

    var body: some View {
        NavigationStack {
            Form {
                Section("Connection details") {
                    TextField("Label (e.g. Personal Developer Team)", text: $label)
                    TextField("Issuer ID", text: $issuerID).textInputAutocapitalization(.never).autocorrectionDisabled()
                    TextField("Key ID", text: $keyID).textInputAutocapitalization(.characters).autocorrectionDisabled()
                }
                Section("App Store Connect API private key") {
                    Button {
                        showingImporter = true
                    } label: {
                        Label(selectedFileName.isEmpty ? "Import .p8 private key" : selectedFileName,
                              systemImage: "key.horizontal")
                    }
                    Text("The key is copied into this device's Keychain. It is not uploaded to DevPortal or sent to Apple as a file.")
                        .font(.footnote).foregroundStyle(.secondary)
                }
                if let errorMessage {
                    Section { Text(errorMessage).foregroundStyle(.red) }
                }
            }
            .navigationTitle("Add Apple Account")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Save") { save() }
                        .disabled(label.trimmingCharacters(in: .whitespaces).isEmpty ||
                                  issuerID.trimmingCharacters(in: .whitespaces).isEmpty ||
                                  keyID.trimmingCharacters(in: .whitespaces).isEmpty ||
                                  selectedKey == nil)
                }
            }
            .fileImporter(isPresented: $showingImporter, allowedContentTypes: [.data, .plainText], allowsMultipleSelection: false) { result in
                do {
                    guard let url = try result.get().first else { return }
                    let access = url.startAccessingSecurityScopedResource()
                    defer { if access { url.stopAccessingSecurityScopedResource() } }
                    selectedKey = try Data(contentsOf: url)
                    selectedFileName = url.lastPathComponent
                    errorMessage = nil
                } catch {
                    errorMessage = "Could not read the selected key file: \(error.localizedDescription)"
                }
            }
        }
    }

    private func save() {
        guard let selectedKey,
              let pem = String(data: selectedKey, encoding: .utf8) else {
            errorMessage = "The selected file is not valid UTF-8 PEM data."
            return
        }
        do {
            _ = try P256.Signing.PrivateKey(pemRepresentation: pem)
            try store.add(label: label.trimmingCharacters(in: .whitespacesAndNewlines),
                          issuerID: issuerID.trimmingCharacters(in: .whitespacesAndNewlines),
                          keyID: keyID.trimmingCharacters(in: .whitespacesAndNewlines),
                          privateKey: selectedKey)
            dismiss()
        } catch {
            errorMessage = "The API key could not be validated or securely saved: \(error.localizedDescription)"
        }
    }
}
