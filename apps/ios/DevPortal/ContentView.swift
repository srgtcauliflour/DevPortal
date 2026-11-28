import SwiftUI

struct ContentView: View {
    @StateObject private var accountStore = AccountStore()
    @State private var showingAddAccount = false

    var body: some View {
        NavigationStack {
            List {
                Section {
                    NavigationLink { InventoryView() } label: {
                        Label("Read-only Team Inventory", systemImage: "list.bullet.rectangle")
                    }
                    NavigationLink { AccountListView() } label: {
                        Label("Apple Developer Accounts (\(accountStore.connections.count))", systemImage: "person.crop.circle")
                    }
                } header: { Text("Workspace") }

                Section("Standalone operation") {
                    Label("Direct Apple API connection", systemImage: "network")
                    Label("Private keys stored in iOS Keychain", systemImage: "lock.shield")
                    Label("No PC or DevPortal cloud required", systemImage: "iphone")
                }

                Section {
                    Text("This milestone provides credential import and read-only inventory. Device registration, certificate creation, P12 export and profile creation are subsequent milestones.")
                        .font(.footnote).foregroundStyle(.secondary)
                }
            }
            .navigationTitle("DevPortal")
            .toolbar {
                ToolbarItem(placement: .primaryAction) {
                    Button { showingAddAccount = true } label: { Image(systemName: "plus") }
                        .accessibilityLabel("Add Apple Developer account")
                }
            }
            .sheet(isPresented: $showingAddAccount) { AddAccountView().environmentObject(accountStore) }
            .environmentObject(accountStore)
        }
    }
}

private struct AccountListView: View {
    @EnvironmentObject private var store: AccountStore
    @State private var errorMessage: String?

    var body: some View {
        List {
            if store.connections.isEmpty {
                ContentUnavailableView("No accounts yet", systemImage: "person.crop.circle.badge.plus",
                                       description: Text("Add your own App Store Connect API key using the plus button on the home screen."))
            }
            ForEach(store.connections) { connection in
                VStack(alignment: .leading, spacing: 4) {
                    Text(connection.label).font(.headline)
                    Text("Key ID: \(connection.keyID)").font(.caption).foregroundStyle(.secondary)
                    Text("Issuer: \(connection.issuerID)").font(.caption2).foregroundStyle(.secondary).lineLimit(1)
                }
                .swipeActions {
                    Button(role: .destructive) {
                        do { try store.remove(connection) }
                        catch { errorMessage = error.localizedDescription }
                    } label: { Label("Remove", systemImage: "trash") }
                }
            }
            if let errorMessage { Text(errorMessage).foregroundStyle(.red) }
        }
        .navigationTitle("Apple Accounts")
    }
}
