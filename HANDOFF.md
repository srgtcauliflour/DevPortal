# DevPortal — AI Handoff and Project State

Canonical pickup document. Read before changing code. Maintained for any AI assistant or contributor continuing the project without chat history.

Last updated: 2026-11-29
Latest verified API-core commit 2bbbbe2aa6d00d9ae04e6a9152355229a59d3afe: Linux Rust core formatting, Clippy, tests and release build passed; Windows formatting, Clippy, tests and release build passed. iOS Simulator and handoff guard passed. Linux/Windows Tauri executable builds are still running for that commit.
Current milestone: native OS credential-vault adapter added in commit 83b9a04. Rustfmt identified four formatting differences; the current follow-up normalises method signatures and test assertions. Recheck full Linux/Windows CI.
Repository: https://github.com/srgtcauliflour/DevPortal
License: Apache-2.0

## Mission and requirements
DevPortal is an open-source, local-first Apple Developer account and signing toolkit with independent native iPhone/iPad, Linux and Windows clients. iPhone works independently wherever iOS and Apple's supported APIs permit. Linux and Windows are full-featured clients, not thin companions, and must work without an iPhone.

No DevPortal backend, relay, hosted signing service, identity provider, telemetry or mandatory cloud dependency. Apple is the only required external service. Bring your own credentials, support multiple Apple API connections and teams, and keep secrets local. No silent key sync. Never log or commit credentials, private keys, P12 bytes, passwords or profile contents.

Optional PC handoff must return the actual completed P12 bytes to the initiating iPhone. iPhone independently validates key/certificate match and expected fingerprint, then saves the P12 in device-only Keychain before success. A CSR cannot reconstruct its private key. Secure Enclave keys are non-exportable. Exportable iPhone software keys require explicit per-task consent.

User authorises direct commits, PRs, merges and workflow management. Prefer major milestones.

## iPhone status
Implemented in apps/ios/DevPortal: SwiftUI navigation; multiple App Store Connect connections; p8 import and device-only Keychain; on-device ES256 JWT and direct API requests; read-only devices/certificates/profiles/Bundle IDs; P-256 software keys and PKCS#10 CSR; Apple certificate requests and key matching; password-protected P12 import and validation; Development/Ad Hoc profile creation and secure persistence; ZIP signing package builder with expiry/device/fingerprint checks.

Not yet verified or implemented: real Apple-account validation; CMS profile parsing and complete installability validation; returned PC P12 handoff; native P12 export from Security.framework identity; signed installable IPA. iOS CI is Simulator only.

## Desktop status
Implemented:
- Rust domain core in desktop/src/lib.rs, safe task IDs and P12 lifecycle state machine requiring iPhone validation before completion.
- desktop/src/apple_api.rs: direct read-only App Store Connect client, PKCS#8 P-256 PEM validation, ES256 JWT creation, devices/certificates/profiles/Bundle IDs inventory, HTTPS-only requests, fixed Apple origin, redirect disabled, 30-second timeout, trusted pagination host/path checks, 20-page/4,000-resource limits and sanitized errors.
- desktop/src/credential_vault.rs: OS-native binary credential storage via Windows Credential Manager and Linux Secret Service; fixed service namespace; validated per-connection IDs; zeroizing read buffers; fail-closed behavior without plaintext fallback.
- Unit tests for JWT claims/signature, invalid credential metadata, pagination allowlist, Apple resource decoding, vault identifier/size validation and fail-closed error mapping.
- Tauri 2 shell with local static UI and navigation.
- Linux and Windows Rust core formatting, Clippy, tests and release builds passed on commit 2bbbbe2. iOS Simulator and handoff guard passed. Tauri executable builds are pending.

Not implemented:
- Desktop account/team management UI and Tauri commands wiring the API client and vault.
- Interactive validation of Secret Service under a logged-in Linux D-Bus session and Windows Credential Manager in a user session.
- Key/CSR/certificate workflows; P12 import/export; CMS profile parser; signing package engine.
- QR/TLS pairing and artifact transfer; installer packaging/signing.
- Real Apple-account API validation. Library unit tests do not prove credentials or live Apple access.
- Do not put .p8 material in browser storage or logs. Credential vault is a Rust library capability only; UI has no access yet.

## Pairing specification
docs/PAIRING-PROTOCOL.md is design only: user-started listener, short-lived QR pairing, TLS 1.3, pinned peer identity, per-task approval, bounded chunk transfer, digest checks, cancellation, P12 return and iPhone-side validation. No transport is implemented.

## Architecture decision
Tauri 2 selected for the Linux/Windows shell. Rust remains the domain/service layer. Frontend assets are local. Sensitive operations belong in Rust/native services, never browser storage. See docs/decisions/0001-tauri-desktop-shell.md.

## Repository map
- apps/ios: native SwiftUI app.
- desktop/src/lib.rs: Rust domain core and public module exports.
- desktop/src/apple_api.rs: Apple JWT and read-only inventory client.
- desktop/src/credential_vault.rs: native OS secure credential store adapter.
- desktop/app: Tauri desktop shell.
- .github/workflows/ios-build.yml: Simulator build, not IPA.
- .github/workflows/desktop-core.yml: Rust core checks.
- .github/workflows/desktop-app.yml: Linux/Windows shell executable build.
- .github/workflows/handoff-required.yml: requires HANDOFF.md update in every push/PR.
- docs/ARCHITECTURE.md, docs/PAIRING-PROTOCOL.md, docs/ROADMAP.md, docs/APPLE-API.md.
- docs/decisions/0001-tauri-desktop-shell.md: framework decision.

## Next milestones
1. Verify keyring 4.2.0 and native vault adapter across Linux/Windows CI; fix all compile, lint and test issues.
2. Add secure Tauri commands and native account UI for multi-account connections; import .p8 only through a native file picker into the OS vault, then call read-only inventory.
3. Add desktop key/CSR/certificate and interoperable password-protected P12 workflows.
4. Implement CMS profile parser/validator and complete signing packages.
5. Implement direct authenticated pairing and actual P12 return-to-iPhone, then independent validation and device-only Keychain persistence.
6. Add installer packaging, signing, SBOM, threat-model review and release hardening.

## Mandatory update protocol
Every implementation, bug fix, refactor, dependency, workflow, UI, architecture or documentation change must update HANDOFF.md in the same commit/PR. Update date, verified state, file map, CI evidence, limitations and next steps. Update README/ROADMAP when public status changes. CI enforces this.

Never mark a placeholder complete. Distinguish implemented, tested, Apple-account validated and physical-device validated. Simulator build is not an IPA. Desktop compilation is not an installer. Commit 2bbbbe2 has full Rust core success on Linux and Windows and iOS Simulator/handoff guard success. The credential-vault commit 83b9a04 failed the formatting gate only; this follow-up corrects formatting. Do not mark the vault milestone green until all tests and platform builds pass.
