# DevPortal

Open-source, local-first Apple Developer account and signing manager.

DevPortal has three independent clients: a native iPhone/iPad app, a Linux desktop app and a Windows desktop app. Each communicates directly with Apple's supported services wherever technically possible. iPhone works independently for supported operations and can optionally hand off desktop-only work—especially P12 packaging—to a paired PC.

**Current status:** iPhone has an implemented account/certificate/profile foundation and signing-package ZIP export. Linux and Windows desktop apps now include native App Store Connect account import, OS credential-vault storage, multiple labelled connections, read-only inventory and local P-256 key / PKCS#10 CSR generation. Signing keys are stored separately in the native OS vault. The desktop account and CSR flows are implemented in Rust/Tauri but still need live Apple-account and interactive native-vault validation. Apple certificate issuance, P12 creation and pairing / P12 return-to-iPhone remain unimplemented.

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
| Linux | Tauri 2 app; native .p8 import, multi-account metadata, direct read-only inventory | Secret Service |
| Windows | Tauri 2 app; native .p8 import, multi-account metadata, direct read-only inventory | Windows Credential Manager |

Desktop account import uses a native file picker. The .p8 bytes are passed directly to Rust, validated as PKCS#8 P-256, then saved in the OS credential store. The web UI never receives the private key. Account labels, Issuer IDs and Key IDs are non-secret local metadata. Inventory requests are GET-only and go directly to Apple's API. The desktop UI does not yet support certificate creation, provisioning changes, P12 operations or pairing.

The iOS Actions workflow builds for Simulator only, not a signed installable IPA. Real-account Apple API validation and physical-device signing/install testing remain separate tasks. Native desktop vault use still needs interactive validation in real logged-in OS sessions.

## Certificates, P12 and provisioning
iPhone can generate an exportable P-256 software key and CSR, request supported Apple certificates, verify the returned certificate against the local key, import password-protected P12 identities and create Development/Ad Hoc profiles through App Store Connect API. It can package an imported P12 and saved profile into a ZIP.

P12 export using an iPhone-generated private key is not implemented natively. The optional PC workflow must return completed P12 bytes to the initiating iPhone. An iPhone-originated identity requires explicit consent to transfer an exportable software private key over an authenticated encrypted session. A CSR alone cannot reconstruct the private key. Secure Enclave keys are non-exportable. The iPhone must independently validate the returned P12 and save it in device-only Keychain before showing success.

## Privacy
Pairing is optional and user initiated. Intended design uses direct TLS 1.3, QR device identity confirmation, per-task approval and bounded transfer. No relay or mandatory cloud service. See docs/PAIRING-PROTOCOL.md.

## Development
Desktop requirements and commands: desktop/README.md. Rust core checks: `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace`; `cargo build --workspace --release`.

Before changing code, read HANDOFF.md, docs/ROADMAP.md, docs/ARCHITECTURE.md, docs/PAIRING-PROTOCOL.md and the desktop ADR. CI enforces handoff updates for every push/PR.
