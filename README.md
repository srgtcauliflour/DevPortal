# DevPortal

Open-source, local-first Apple Developer account and signing manager.

DevPortal has three independent clients: a native iPhone/iPad app, a Linux desktop app and a Windows desktop app. Each communicates directly with Apple's supported services wherever technically possible. iPhone works independently for supported operations and can optionally hand off desktop-only work—especially P12 packaging—to a paired PC.

**Current status:** iPhone has an implemented account/certificate/profile foundation and signing-package ZIP export. Linux and Windows desktop apps now include native App Store Connect account import, OS credential-vault storage, multiple labelled connections, read-only inventory and local P-256 key / PKCS#10 CSR generation, explicit iOS Development/Distribution certificate requests and returned certificate-to-key matching. Signing keys, CSRs and verified public certificates are stored separately in the native OS vault. These signing operations pass CI but still need live Apple-account validation. Desktop password-protected P12 creation, strict round-trip verification and native save are implemented in code. Direct one-shot TLS 1.3 P12 handoff and an iPhone-side receiver are implemented in code; simulator CI passes, while physical-device validation is pending. The separate BoringTun spike passed a 193.83-second Linux kernel WireGuard interoperability run; this does not validate the packaged VPN or its other platform integrations.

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
| Linux | Tauri 2 app; native .p8 import, multi-account metadata, direct Apple API inventory, certificate issuance, P12 creation and direct iPhone handoff (validation pending) | Secret Service |
| Windows | Tauri 2 app; native .p8 import, multi-account metadata, direct Apple API inventory, certificate issuance, P12 creation and direct iPhone handoff (validation pending) | Windows Credential Manager |

Desktop account import uses a native file picker. The .p8 bytes are passed directly to Rust, validated as PKCS#8 P-256, then saved in the OS credential store. The web UI never receives the private key. Account labels, Issuer IDs and Key IDs are non-secret local metadata. Inventory requests are GET-only and go directly to Apple's API. The desktop UI can request iOS Development and iOS Distribution certificates after an explicit confirmation; it verifies the returned X.509 P-256 public key matches the locally stored private key before saving the certificate. Desktop P12 generation now combines the saved local key and verified Apple certificate in Rust, strictly re-imports and compares key/certificate bytes, then saves through a native file dialog. P12 bytes never enter the webview. The password is entered in the desktop UI and passed over Tauri IPC to the native Rust command; it is never persisted or logged and is held in a zeroizing buffer there. P12 bytes never return to the webview. Direct handoff uses a one-time token and TLS 1.3 certificate pin; physical-device validation is pending.

The normal iOS Build workflow targets Xcode 27 / iOS 27 Simulator. A separate manual Ad Hoc IPA workflow is available when the repository's Apple Distribution P12, password, matching Ad Hoc profile and Team ID secrets are configured. Simulator CI alone is not an installable IPA. Real-account Apple API validation and physical-device signing/install testing remain separate tasks. Native desktop vault use still needs interactive validation in real logged-in OS sessions.

## Certificates, P12 and provisioning
iPhone can generate an exportable P-256 software key and CSR, request supported Apple certificates, verify the returned certificate against the local key, import password-protected P12 identities and create Development/Ad Hoc profiles through App Store Connect API. It can package an imported P12 and saved profile into a ZIP.

P12 export using an iPhone-generated private key is not implemented natively. The optional PC workflow must return completed P12 bytes to the initiating iPhone. An iPhone-originated identity requires explicit consent to transfer an exportable software private key over an authenticated encrypted session. A CSR alone cannot reconstruct the private key. Secure Enclave keys are non-exportable. The iPhone must independently validate the returned P12 and save it in device-only Keychain before showing success.

## Privacy
Pairing is optional and user initiated. The current direct desktop-to-iPhone P12 path uses one-shot TLS 1.3 on the local network. A packaged DevPortal Private Network is now specified for remote access: a WireGuard-compatible peer-to-peer tunnel embedded in the iPhone app and Linux/Windows clients, scoped only to DevPortal services. This VPN is design-only and not implemented yet. It requires Apple's Network Extension entitlement on iPhone, OS-level tunnel permissions and a publicly reachable desktop endpoint; CGNAT or blocked inbound UDP may prevent relay-free access. No hosted relay or third-party VPN app is planned. See docs/PAIRING-PROTOCOL.md and docs/PRIVATE-NETWORK.md.

## Development
Desktop requirements and commands: desktop/README.md. Rust core checks: `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace`; `cargo build --workspace --release`.

Before changing code, read HANDOFF.md, docs/ROADMAP.md, docs/ARCHITECTURE.md, docs/PAIRING-PROTOCOL.md and the desktop ADR. CI enforces handoff updates for every push/PR.
