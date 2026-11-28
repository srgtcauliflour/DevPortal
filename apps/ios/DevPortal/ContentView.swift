import SwiftUI

struct ContentView: View {
    @State private var selection: WorkspaceSection? = .overview

    var body: some View {
        NavigationSplitView {
            List(selection: $selection) {
                ForEach(WorkspaceSection.allCases, id: \.self) { section in
                    Label(section.title, systemImage: section.symbol).tag(section as WorkspaceSection?)
                }
            }
            .navigationTitle("DevPortal")
        } detail: {
            Group {
                switch selection ?? .overview {
                case .overview: OverviewView()
                case .accounts: PlaceholderView(title: "Apple Accounts", detail: "Add your own App Store Connect API keys. Multiple Developer Teams are supported.")
                case .devices: PlaceholderView(title: "Devices", detail: "Register and manage devices directly with Apple when API permissions allow.")
                case .certificates: PlaceholderView(title: "Certificates & Keys", detail: "Generate local keys and CSRs, then manage Apple-issued certificates.")
                case .profiles: PlaceholderView(title: "Provisioning Profiles", detail: "Create, inspect and export Development and Ad Hoc profiles.")
                }
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            .background(Color(uiColor: .systemGroupedBackground))
        }
    }
}

private enum WorkspaceSection: CaseIterable, Hashable {
    case overview, accounts, devices, certificates, profiles
    var title: String {
        switch self {
        case .overview: "Overview"
        case .accounts: "Apple Accounts"
        case .devices: "Devices"
        case .certificates: "Certificates & Keys"
        case .profiles: "Provisioning Profiles"
        }
    }
    var symbol: String {
        switch self {
        case .overview: "square.grid.2x2"
        case .accounts: "person.crop.circle"
        case .devices: "iphone"
        case .certificates: "key.horizontal"
        case .profiles: "doc.badge.gearshape"
        }
    }
}

private struct OverviewView: View {
    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 18) {
                Text("Your developer workspace").font(.largeTitle.bold())
                Text("Manage Apple Developer teams and signing assets directly from this device.")
                    .foregroundStyle(.secondary)
                ContentUnavailableView(
                    "No accounts connected",
                    systemImage: "person.crop.circle.badge.plus",
                    description: Text("Add an App Store Connect API key to get started. Your credentials stay on this device.")
                )
            }.padding()
        }.navigationTitle("Overview")
    }
}

private struct PlaceholderView: View {
    let title: String
    let detail: String
    var body: some View {
        ContentUnavailableView(title, systemImage: "wrench.and.screwdriver", description: Text(detail))
            .navigationTitle(title)
    }
}
