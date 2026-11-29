# DevPortal desktop clients

The desktop product uses Tauri 2 + Rust. The Rust domain core is in this directory's root crate; the cross-platform application is in app/.

## Current status
- Rust domain core: P12 task lifecycle, direct read-only App Store Connect client and native credential vault adapter.
- Apple API client: PKCS#8 P-256 credential validation, ES256 JWT, HTTPS-only requests, fixed Apple origin, bounded pagination and read-only devices/certificates/profiles/Bundle IDs.
- Credential vault: binary .p8 storage through Windows Credential Manager or Linux Secret Service. No plaintext fallback. Loaded secrets use zeroizing buffers.
- Desktop commands: native .p8 file picker, key validation, OS-vault storage, local metadata list, account removal and direct inventory refresh.
- Desktop UI: multiple labelled Apple API connections and inventory counts/resource lists. The browser UI never receives the .p8 contents.
- Unit tests cover JWT claims/signature, invalid credential metadata, pagination URL restrictions, Apple resource decoding, vault ID validation and fail-closed error mapping.
- Not implemented: certificate issuance, key/CSR management, P12 import/export, provisioning writes, CMS parsing or iPhone pairing.
- Live Apple-account and interactive OS-vault session validation remain required. Installer packaging remains disabled.

## Requirements
Rust stable, Node.js 22+ and npm. Linux requires GTK 3, WebKit2GTK 4.1, librsvg, OpenSSL and the native build dependencies listed in Actions. The credential vault uses the desktop Secret Service session on Linux; Windows uses the native Credential Manager. The native .p8 picker uses the platform file-dialog API.

## Run
From desktop/app run npm install, then npm run dev. Use npm run build to compile.

Run core checks from desktop/: cargo fmt --all -- --check; cargo clippy --workspace --all-targets -- -D warnings; cargo test --workspace; cargo build --workspace --release.

Sensitive operations are implemented in Rust commands. Never put API keys, private keys, P12 passwords or P12 bytes in browser storage, frontend logs or application logs.
