# DevPortal desktop clients

The desktop product uses Tauri 2 + Rust. The Rust domain crate is in this directory's root; the cross-platform application is in `app/`.

## Current status

Implemented in code:
- Rust domain core with P12 task lifecycle and validation-before-completion.
- Direct read-only App Store Connect client with PKCS#8 P-256 credential validation, ES256 JWT, HTTPS-only requests, fixed Apple origin, bounded pagination and inventory for devices, certificates, Bundle IDs and profiles.
- Native Linux Secret Service and Windows Credential Manager storage. No plaintext fallback; loaded secrets use zeroizing buffers.
- Native .p8 file picker, credential validation, OS-vault import, multiple labelled account connections and local non-secret metadata.
- Read-only desktop inventory UI.
- P-256 software key generation, PKCS#10 CSR creation, explicit iOS Development/Distribution certificate requests and returned X.509 certificate-to-key matching. CI and live Apple-account validation are still required.
- Password-protected desktop P12 creation from the stored key and verified certificate, strict round-trip key/certificate validation and native save dialog. Apple-platform interoperability testing is pending.
- Direct desktop-created P12 transfer to the iPhone over a one-shot TLS 1.3 connection, with private-LAN-only binding, ephemeral certificate pin, one-time token, bounded payload and iPhone-side digest/fingerprint/key-match validation before device-only Keychain persistence. Linux/Windows, iOS Simulator and handoff-enforcement CI pass. Physical-device end-to-end validation is pending.
- A pinned BoringTun 0.7.1 development-only compatibility test. It exercises a two-peer handshake and bidirectional encrypted IPv4 packet exchange in memory. It does not add a production VPN dependency or a working tunnel.

Not yet validated or implemented:
- Live Apple-account inventory and certificate issuance using real user credentials.
- Interactive Secret Service and Windows Credential Manager validation in logged-in desktop sessions.
- Physical iPhone validation of local-network permission, pinned TLS, transfer and Keychain persistence.
- Desktop P12 import, CMS provisioning-profile parsing and complete desktop signing-package generation.
- QR pairing and iPhone-originated software-key export.
- Packaged private-network/VPN implementation: no UDP endpoint, TUN adapter, route configuration, iOS Network Extension, Windows driver or remote P12 path exists.
- Installer packaging/signing and release hardening.

## Requirements

Rust stable, Node.js 22+ and npm. Linux requires GTK 3, WebKit2GTK 4.1, librsvg, OpenSSL and the native build dependencies listed in Actions. The credential vault uses the desktop Secret Service session on Linux; Windows uses the native Credential Manager. The native .p8 picker uses the platform file-dialog API.

## Run

From `desktop/app` run `npm install`, then `npm run dev`. Use `npm run build` to compile.

Run core checks from `desktop/`:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --workspace --release
```

Sensitive operations are implemented in Rust commands. Never put API keys, private keys, P12 passwords or P12 bytes in browser storage, frontend logs or application logs.

## Password-protected P12 export

After generating a P-256 key/CSR and issuing a matching Apple certificate, use the Certificates & keys view to create a P12. Password entry and PKCS#12 construction stay in the Rust process. The output is strictly re-imported and checked against the stored private key and certificate before the native save dialog writes it. Passwords and P12 bytes are never returned to the web UI or saved by DevPortal.

## Direct iPhone handoff

The desktop starts the one-shot receiver only after explicit user action. The receiver binds to a selected private IPv4 interface, accepts one TLS 1.3 connection, pins the ephemeral certificate on the phone, requires a one-time token and expires after three minutes. The iPhone validates the bounded P12 payload and saves it only after its own key/certificate checks. Linux/Windows desktop builds and iOS Simulator compilation pass in CI. Physical-device validation still needs an Ad Hoc install on a registered iPhone; see `../docs/PAIRING-PROTOCOL.md` for the test checklist. The iOS Ad Hoc workflow requires its existing signing secrets and a profile containing the device UDID.

## Private Network research spike

The pinned BoringTun dependency is currently development-only. Its in-memory test checks handshake completion and encrypted packet exchange in both directions. It is not a usable VPN. The next work must prove timer/UDP orchestration and platform adapters before any user-facing tunnel feature is claimed. See `../docs/PRIVATE-NETWORK.md`.
