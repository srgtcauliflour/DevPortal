
import Foundation

enum ProvisioningProfileType: String, CaseIterable, Identifiable {
    case development = "IOS_APP_DEVELOPMENT"
    case adHoc = "IOS_APP_ADHOC"

    var id: String { rawValue }
    var title: String { self == .development ? "iOS Development" : "iOS Ad Hoc" }
    var requiresDevices: Bool { true }
    var requiredCertificateType: String { self == .development ? "IOS_DEVELOPMENT" : "IOS_DISTRIBUTION" }
}

struct ProvisioningResource: Identifiable, Hashable {
    let id: String
    let type: String
    let title: String
    let detail: String
    let state: String
}

struct ProvisioningOptions {
    let bundleIDs: [ProvisioningResource]
    let certificates: [ProvisioningResource]
    let devices: [ProvisioningResource]
}

struct CreatedProvisioningProfile {
    let id: String
    let name: String
    let uuid: String?
    let profileType: String
    let profileState: String?
    let expirationDate: Date?
    let data: Data
}
