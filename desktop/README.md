# DevPortal desktop clients

The desktop product uses Tauri 2 + Rust. The Rust domain core is in this directory's root crate; the cross-platform application is in app/.

## Current status
- Rust domain core: P12 task lifecycle, direct read-only App Store Connect client and native credential vault adapter.
- Apple API client: PKCS#8 P-256 credential validation, ES256 JWT, HTTPS-only requests, fixed Apple origin, bounded pagination and read-only devices/certificates/profiles/Bundle IDs.
- Credential vault: binary .p8 storage through Windows Credential Manager or Linux Secret Service. No plaintext fallback. Loaded secrets use zeroizing buffers.
- Desktop commands: native .p8 file picker, key validation, OS-vault storage, local metadata list, account removal, direct inventory refresh and P-256 CSR generation.
- Signing keys use a separate OS-vault namespace from App Store Connect API credentials. The CSR is the only signing artifact returned to the UI; private key bytes never enter the webview. Verified certificate records use a key containing the signing-key ID, certificate type and Apple certificate ID, preventing a later certificate issuance from overwriting an earlier certificate.
- Account metadata updates use same-directory atomic replacement to support repeated saves on Windows and Linux.
- Desktop UI: multiple labelled Apple API connections and inventory counts/resource lists. The browser UI never receives the .p8 contents.
- Unit tests cover JWT claims/signature, invalid credential metadata, pagination URL restrictions, Apple resource decoding, vault ID validation and fail-closed error mapping.
- Implemented in code: local P-256 key generation, PKCS#10 CSR creation, explicit iOS Development/Distribution certificate requests and X.509 P-256 key matching. CI and live Apple-account validation are pending.
- Not implemented: P12 import/export, provisioning writes, CMS parsing or iPhone pairing.
- Live Apple-account and interactive OS-vault session validation remain required. Installer packaging remains disabled.

## Requirements
Rust stable, Node.js 22+ and npm. Linux requires GTK 3, WebKit2GTK 4.1, librsvg, OpenSSL and the native build dependencies listed in Actions. The credential vault uses the desktop Secret Service session on Linux; Windows uses the native Credential Manager. The native .p8 picker uses the platform file-dialog API.

## Run
From desktop/app run npm install, then npm run dev. Use npm run build to compile.

Run core checks from desktop/: cargo fmt --all -- --check; cargo clippy --workspace --all-targets -- -D warnings; cargo test --workspace; cargo build --workspace --release.

Sensitive operations are implemented in Rust commands. Never put API keys, private keys, P12 passwords or P12 bytes in browser storage, frontend logs or application logs.
\n\n## Password-protected P12 export\nAfter generating a P-256 key/CSR and issuing a matching Apple certificate, use the Certificates & keys view to create a P12. Password entry and PKCS#12 construction stay in the Rust process. The output is strictly re-imported and checked against the stored private key and certificate before the native save dialog writes it. Passwords and P12 bytes are never returned to the web UI or saved by DevPortal. Use a strong password and keep it separately; direct iPhone pairing/return is not yet implemented.\n