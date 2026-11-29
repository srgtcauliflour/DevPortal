# DevPortal

Open-source, local-first Apple Developer account and signing manager.

DevPortal is designed as three independent clients: a native iPhone/iPad app, a Linux desktop app and a Windows desktop app. Each client communicates directly with Apple's supported services wherever technically possible. The iPhone works independently for supported operations and can optionally hand off desktop-only work—especially P12 packaging—to a paired PC.

**Current status:** the iPhone has an implemented account/certificate/profile foundation and signing-package ZIP export. The desktop currently has a tested Rust domain-core foundation, not a finished GUI application. Pairing and P12 return-to-iPhone are specified but not implemented yet.

## Product principles

- Standalone clients; no mandatory PC server or vendor-hosted backend.
- Bring your own App Store Connect API credentials; no central DevPortal account.
- Multiple Apple API connections and team contexts.
- Secrets remain in platform secure storage and are never silently synced.
- Optional direct, encrypted, user-approved iPhone ↔ desktop handoff.
- Apache-2.0 licensed and community maintained.

## Platforms and current status

| Client | Current implementation | Secure storage target |
|---|---|---|
| iPhone/iPad | SwiftUI app; account connections, inventory, CSR/certificate flows, P12 import, provisioning profiles and ZIP signing-package builder | iOS device-only Keychain |
| Linux | Rust domain core and CI pass; desktop GUI and Apple workflows planned | Secret Service/libsecret |
| Windows | Rust domain core and CI pass; desktop GUI and Apple workflows planned | Windows Credential Manager / DPAPI |

The iOS GitHub Actions workflow currently builds for the iOS Simulator. It does not yet produce a signed, installable IPA. Real-account Apple API validation and physical-device signing/install testing remain separate tasks.

## Apple account setup

Each user imports their own App Store Connect API key, Key ID and Issuer ID. The private key is stored locally in the platform secure store. Users can add multiple connections for different account/team contexts. Permissions are those granted by Apple. DevPortal never asks for Apple Account passwords or two-factor authentication codes.

## Certificates, P12 and provisioning

The iPhone can generate an exportable P-256 software key and CSR, request supported Apple certificates, verify the returned certificate against the local key, import existing password-protected P12 identities, and create Development/Ad Hoc provisioning profiles through the App Store Connect API. It can package an imported P12 and a saved profile into a ZIP with a password-free manifest.

P12 export using an iPhone-generated private key is not implemented natively. The planned optional PC workflow lets the iPhone initiate P12 packaging and receive the completed P12 bytes back. For an iPhone-originated identity, this requires explicit consent to transfer an exportable software private key over the authenticated encrypted session. A CSR alone is insufficient to reconstruct the private key. Secure Enclave keys are non-exportable and cannot be used for this handoff.

The receiving iPhone must independently validate the returned P12—including certificate/private-key match and expected certificate fingerprint—and save it in device-only Keychain before showing success. The PC must also be able to create and manage P12 identities independently.

Never put P12 passwords or private keys in manifests, logs, metadata or source control.

## Pairing and privacy

Pairing is optional. The intended design uses direct TLS 1.3, QR-based device identity confirmation, per-task user approval and bounded artifact transfer. There is no DevPortal relay or mandatory cloud service. See [docs/PAIRING-PROTOCOL.md](docs/PAIRING-PROTOCOL.md).

## Repository layout

- `apps/ios/` — native SwiftUI iPhone app.
- `desktop/` — Rust cross-platform desktop domain core; GUI is planned.
- `.github/workflows/` — iOS simulator and Linux/Windows core CI, plus a handoff freshness guard.
- `docs/ARCHITECTURE.md` — product and platform architecture.
- `docs/PAIRING-PROTOCOL.md` — secure handoff specification.
- `docs/ROADMAP.md` — implementation milestones and status.
- `HANDOFF.md` — canonical AI/contributor pickup guide, project state and mandatory update protocol.
- `SECURITY.md` — security policy.

## Development

Desktop Rust core (stable Rust toolchain):

```sh
cd desktop
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --workspace --release
```

For iOS project generation and simulator build, see [apps/ios/README.md](apps/ios/README.md) and [the iOS Actions workflow](.github/workflows/ios-build.yml).

## Contribution and project status

Before changing code, read [HANDOFF.md](HANDOFF.md), [docs/ROADMAP.md](docs/ROADMAP.md), [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md), [docs/PAIRING-PROTOCOL.md](docs/PAIRING-PROTOCOL.md) and [SECURITY.md](SECURITY.md).

**Every change must update `HANDOFF.md` in the same commit/PR.** GitHub Actions checks pushes and pull requests for a handoff update, so omissions are visible as a failed check. This is a CI guard, not a guarantee against repository administrators bypassing or disabling it. Update the roadmap and this README when status or user-facing behaviour changes.

See [LICENSE](LICENSE) for Apache-2.0 terms.
