# DevPortal desktop clients

The desktop product uses Tauri 2 + Rust. The Rust domain core is in this directory's root crate; the first Tauri application shell is in app/.

## Current status
- Rust domain core: P12 task lifecycle and validation, direct read-only App Store Connect client, and native credential vault adapter.
- Apple API client: PKCS#8 P-256 credential validation, ES256 JWT, HTTPS-only requests, fixed Apple origin, bounded pagination and read-only devices/certificates/profiles/Bundle IDs.
- Credential vault: binary .p8 storage through Windows Credential Manager or Linux Secret Service. No plaintext fallback. Loaded secrets use zeroizing buffers.
- Tests cover JWT claims/signature, invalid credential metadata, pagination URL restrictions, Apple resource decoding, vault ID validation and fail-closed error mapping.
- Tauri application: cross-platform shell with local navigation. Linux and Windows executable builds passed on the previous API-only commit; the current vault dependency requires fresh CI verification.
- Not connected yet: desktop account UI, Tauri API commands, certificates, P12 processing, provisioning profile creation or pairing.
- Installer packaging remains disabled.

## Requirements
Rust stable, Node.js 22+ and npm. Linux requires GTK 3, WebKit2GTK 4.1, librsvg, OpenSSL and the native build dependencies listed in Actions. The credential vault uses the desktop Secret Service session on Linux; Windows uses the native Credential Manager.

## Run
From desktop/app run npm install, then npm run dev. Use npm run build to compile.

Run core checks from desktop/: cargo fmt --all -- --check; cargo clippy --workspace --all-targets -- -D warnings; cargo test --workspace; cargo build --workspace --release.

The frontend is static local content. Sensitive operations must be implemented in Rust and exposed through narrowly scoped Tauri commands. Never store API keys, private keys, P12 passwords or P12 bytes in browser storage or logs.
