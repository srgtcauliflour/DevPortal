# DevPortal desktop clients

The desktop product uses Tauri 2 + Rust. The Rust domain core is in this directory's root crate; the first Tauri application shell is in app/.

## Current status
- Rust domain core: P12 task lifecycle and validation, plus a direct read-only App Store Connect client.
- Apple API client: PKCS#8 P-256 credential validation, ES256 JWT, HTTPS-only requests, fixed Apple origin, bounded pagination and read-only devices/certificates/profiles/Bundle IDs.
- Tests cover JWT claims/signature, invalid credential metadata, Apple pagination URL restrictions and resource decoding.
- Tauri application: cross-platform shell with local navigation. Linux and Windows executable builds pass.
- Not connected yet: desktop account UI, native OS credential vault, Tauri API commands, certificates, P12 processing, provisioning profile creation or pairing.
- Installer packaging remains disabled; installer metadata/signing and packaging are separate work.

## Requirements
Rust stable, Node.js 22+ and npm. Linux requires GTK 3, WebKit2GTK 4.1, librsvg, OpenSSL and the native build dependencies listed in Actions. Windows requires Microsoft C++ Build Tools and WebView2 runtime.

## Run
From desktop/app run npm install, then npm run dev. Use npm run build to compile.

Run core checks from desktop/: cargo fmt --all -- --check; cargo clippy --workspace --all-targets -- -D warnings; cargo test --workspace; cargo build --workspace --release.

The frontend is static local content. Sensitive operations must be implemented in Rust and exposed through narrowly scoped Tauri commands. Never store API keys, private keys, P12 passwords or P12 bytes in browser storage or logs.
