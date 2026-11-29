# DevPortal

Open-source, local-first Apple Developer account and signing manager.

DevPortal has three independent clients: a native iPhone/iPad app, a Linux desktop app and a Windows desktop app. Each communicates directly with Apple's supported services wherever technically possible. iPhone works independently for supported operations and can optionally hand off desktop-only work—especially P12 packaging—to a paired PC.

**Current status:** iPhone has an implemented account/certificate/profile foundation and signing-package ZIP export. Linux and Windows desktop executables build successfully. The Rust desktop core now includes a tested, direct read-only App Store Connect API client and a native OS credential-vault adapter (Windows Credential Manager / Linux Secret Service). These are library capabilities; the desktop UI and Tauri commands are not connected to them yet. Pairing and P12 return-to-iPhone remain specified but unimplemented.

## Principles
- Standalone clients; no mandatory PC server or vendor-hosted backend.
- Bring your own App Store Connect API credentials; no central DevPortal account.
- Multiple Apple API connections and team contexts.
- Secrets remain in platform secure storage and are never silently synced.
- Optional direct, encrypted, user-approved iPhone ↔ desktop handoff.
- Apache-2.0 licensed.

## Platforms
| Client | Current implementation | Secure storage |
|---|---|---|
| iPhone/iPad | SwiftUI app; account connections, inventory, CSR/certificate flows, P12 import, provisioning profiles and ZIP builder | iOS device-only Keychain |
| Linux | Tauri 2 shell, Rust domain core, direct read-only Apple API client and Secret Service vault adapter | Secret Service |
| Windows | Tauri 2 shell, Rust domain core, direct read-only Apple API client and Credential Manager vault adapter | Windows Credential Manager |

The iOS Actions workflow builds for Simulator only, not a signed installable IPA. Real-account Apple API validation and physical-device signing/install testing remain separate tasks. Native desktop vault use still needs interactive validation in a real logged-in OS session.

## Desktop
The desktop shell uses Tauri 2, a Rust service/domain layer and local frontend assets. The Rust library can authenticate directly to Apple's API and read four inventory collections. It also provides OS-native binary credential storage with no plaintext fallback. Neither capability is yet wired to the desktop UI or Tauri commands. See desktop/README.md and docs/decisions/0001-tauri-desktop-shell.md.

## Certificates, P12 and provisioning
iPhone can generate an exportable P-256 software key and CSR, request supported Apple certificates, verify the returned certificate against the local key, import password-protected P12 identities and create Development/Ad Hoc profiles through App Store Connect API. It can package an imported P12 and saved profile into a ZIP.

P12 export using an iPhone-generated private key is not implemented natively. The optional PC workflow must return completed P12 bytes to the initiating iPhone. An iPhone-originated identity requires explicit consent to transfer an exportable software private key over an authenticated encrypted session. A CSR alone cannot reconstruct the private key. Secure Enclave keys are non-exportable. The iPhone must independently validate the returned P12 and save it in device-only Keychain before showing success.

## Privacy
Pairing is optional and user initiated. Intended design uses direct TLS 1.3, QR device identity confirmation, per-task approval and bounded transfer. No relay or mandatory cloud service. See docs/PAIRING-PROTOCOL.md.

## Development
Desktop requirements and commands: desktop/README.md. Rust core checks: `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace`; `cargo build --workspace --release`.

Before changing code, read HANDOFF.md, docs/ROADMAP.md, docs/ARCHITECTURE.md, docs/PAIRING-PROTOCOL.md and the desktop ADR. CI enforces handoff updates for every push/PR.
