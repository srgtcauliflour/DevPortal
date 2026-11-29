# DevPortal

Open-source, local-first Apple Developer account and signing manager.

DevPortal has three independent clients: a native iPhone/iPad app, a Linux desktop app and a Windows desktop app. Each communicates directly with Apple's supported services wherever technically possible. iPhone works independently for supported operations and can optionally hand off desktop-only work—especially P12 packaging—to a paired PC.

**Current status:** iPhone has an implemented account/certificate/profile foundation and signing-package ZIP export. Desktop now has a Tauri 2 native application shell and tested Rust domain core. The shell is navigation only; Apple account, vault, signing and pairing functions are not connected. Linux desktop executable now builds and uploads successfully. Windows rejected the first ICO format (RC2176); a classic DIB-format ICO has been committed and awaits CI verification. Pairing and P12 return-to-iPhone remain specified but unimplemented.

## Principles
- Standalone clients; no mandatory PC server or vendor-hosted backend.
- Bring your own App Store Connect API credentials; no central DevPortal account.
- Multiple Apple API connections and team contexts.
- Secrets remain in platform secure storage and are never silently synced.
- Optional direct, encrypted, user-approved iPhone ↔ desktop handoff.
- Apache-2.0 licensed.

## Platforms
| Client | Current implementation | Secure storage target |
|---|---|---|
| iPhone/iPad | SwiftUI app; account connections, inventory, CSR/certificate flows, P12 import, provisioning profiles and ZIP builder | iOS device-only Keychain |
| Linux | Tauri 2 shell, Rust domain core and CI build | Secret Service |
| Windows | Tauri 2 shell, Rust domain core and CI build | Windows Credential Manager |

The iOS Actions workflow builds for Simulator only, not a signed installable IPA. Real-account Apple API validation and physical-device signing/install testing remain separate tasks.

## Desktop
The desktop shell uses Tauri 2, a Rust service/domain layer and local frontend assets. Initial navigation covers accounts, inventory, certificates, provisioning, signing packages and iPhone pairing. These feature areas remain placeholders until their services are implemented. See desktop/README.md and docs/decisions/0001-tauri-desktop-shell.md.

## Certificates, P12 and provisioning
iPhone can generate an exportable P-256 software key and CSR, request supported Apple certificates, verify the returned certificate against the local key, import password-protected P12 identities and create Development/Ad Hoc profiles through App Store Connect API. It can package an imported P12 and saved profile into a ZIP.

P12 export using an iPhone-generated private key is not implemented natively. The optional PC workflow must return completed P12 bytes to the initiating iPhone. An iPhone-originated identity requires explicit consent to transfer an exportable software private key over an authenticated encrypted session. A CSR alone cannot reconstruct the private key. Secure Enclave keys are non-exportable. The iPhone must independently validate the returned P12 and save it in device-only Keychain before showing success.

## Privacy
Pairing is optional and user initiated. Intended design uses direct TLS 1.3, QR device identity confirmation, per-task approval and bounded transfer. No relay or mandatory cloud service. See docs/PAIRING-PROTOCOL.md.

## Development
Desktop requirements and commands: desktop/README.md. Rust core checks: cargo fmt --all -- --check; cargo clippy --workspace --all-targets -- -D warnings; cargo test --workspace; cargo build --workspace --release.

Before changing code, read HANDOFF.md, docs/ROADMAP.md, docs/ARCHITECTURE.md, docs/PAIRING-PROTOCOL.md and the desktop ADR. CI enforces handoff updates for every push/PR.
