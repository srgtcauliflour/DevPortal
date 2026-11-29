# ADR 0001: Tauri 2 desktop shell

- Status: Accepted for the desktop application shell
- Date: 2026-11-29

## Context
DevPortal requires first-class Linux and Windows clients. The existing Rust domain crate remains the shared workflow layer. The UI must not directly access API keys, private keys or P12 bytes; privileged operations belong in Rust commands and native vault adapters.

## Decision
Use Tauri 2 for the desktop shell, with the existing Rust crate as the domain layer and local static frontend assets.

Reasons: Rust is already the desktop core language; Tauri targets Linux and Windows; a narrow command surface supports least-privilege permissions; no hosted UI or runtime service is required; Tauri and standard tooling are MIT/Apache-2.0 licensed.

## Security posture
- Begin with only core:default capability permissions.
- Do not add shell, arbitrary filesystem, remote URL or broad HTTP permissions for convenience.
- Keep credentials, signing keys, passwords and PKCS#12 processing in Rust/native services, never browser storage.
- Implement Windows Credential Manager and Linux Secret Service adapters. Fail closed if unavailable; no plaintext fallback.
- Review every plugin and transitive dependency before adoption.
- Apple API access remains direct from the client; no DevPortal backend or relay.

## Trade-offs
Tauri relies on the platform webview. Rendering and packaging need testing on supported Linux desktop environments and Windows versions. The initial shell has no account, credential, network or signing operations. Installer packaging and OS-vault integration are separate milestones.

## References
- https://v2.tauri.app/start/prerequisites/
- https://v2.tauri.app/plugin/
- https://github.com/tauri-apps/tauri
