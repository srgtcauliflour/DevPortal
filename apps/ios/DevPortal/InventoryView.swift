import SwiftUI

struct InventoryView: View {
    @EnvironmentObject private var store: AccountStore
    @State private var selectedID: UUID?
    @State private var inventory = TeamInventory()
    @State private var isLoading = false
    @State private var errorMessage: String?

    var body: some View {
        List {
            Section("Developer Team connection") {
                if store.connections.isEmpty {
                    ContentUnavailableView("No accounts connected", systemImage: "person.crop.circle.badge.plus",
                                           description: Text("Add an App Store Connect API key to load team inventory."))
                } else {
                    Picker("Account", selection: $selectedID) {
                        ForEach(store.connections) { connection in
                            Text(connection.label).tag(Optional(connection.id))
                        }
                    }
                    Button {
                        Task { await refresh() }
                    } label: {
                        if isLoading { ProgressView() } else { Label("Refresh read-only inventory", systemImage: "arrow.clockwise") }
                    }.disabled(isLoading || selectedID == nil)
                }
            }
            if let errorMessage {
                Section("Apple API response") { Text(errorMessage).foregroundStyle(.red).font(.footnote) }
            }
            inventorySection("Devices", records: inventory.devices, symbol: "iphone")
            inventorySection("Certificates", records: inventory.certificates, symbol: "checkmark.seal")
            inventorySection("Provisioning Profiles", records: inventory.profiles, symbol: "doc.text")
            inventorySection("App IDs", records: inventory.bundleIDs, symbol: "app")
        }
        .navigationTitle("Team Inventory")
        .onAppear { if selectedID == nil { selectedID = store.connections.first?.id } }
        .onChange(of: store.connections) { _, items in
            if !items.contains(where: { $0.id == selectedID }) { selectedID = items.first?.id }
        }
    }

    @ViewBuilder
    private func inventorySection(_ title: String, records: [InventoryRecord], symbol: String) -> some View {
        Section {
            if records.isEmpty {
                Text("No data loaded").foregroundStyle(.secondary)
            } else {
                ForEach(records) { record in
                    Label {
                        VStack(alignment: .leading, spacing: 3) {
                            Text(record.title)
                            Text(record.detail).font(.caption).foregroundStyle(.secondary)
                        }
                    } icon: { Image(systemName: symbol).foregroundStyle(.secondary) }
                }
            }
        } header: { Text("\(title) · \(records.count)") }
    }

    @MainActor
    private func refresh() async {
        guard let id = selectedID,
              let connection = store.connections.first(where: { $0.id == id }) else { return }
        isLoading = true
        errorMessage = nil
        defer { isLoading = false }
        do {
            let keyData = try store.privateKey(for: connection)
            guard let pem = String(data: keyData, encoding: .utf8) else {
                throw AppStoreConnectError.invalidPrivateKey
            }
            inventory = try await AppStoreConnectClient(connection: connection, privateKeyPEM: pem).fetchInventory()
        } catch {
            errorMessage = error.localizedDescription
        }
    }
}
