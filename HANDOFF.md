# DevPortal — AI Handoff and Project State

Canonical pickup document. Read before changing code. Maintained for any AI assistant or contributor continuing the project without chat history.

Last updated: 2026-11-29
Latest CI commit 7d328880104449c3e87ab717003d02e2f29e3ffb: handoff guard passed; Rust core format check still identified three formatting differences in existing test assertions. The follow-up normalises those lines and removes an unused constant before compilation/lint/test results are evaluated.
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
- Unit tests for JWT header/claims and raw 64-byte ES256 signature verification, invalid credential metadata, pagination allowlist and Apple resource decoding.
- Tauri 2 shell with local static UI and navigation.
- Linux and Windows desktop executable CI builds passed on 18d7479; API milestone is awaiting full compile/test verification.

Not implemented:
- Desktop account/team management UI and Tauri commands wiring the API client.
- Linux Secret Service or Windows Credential Manager integration.
- Key/CSR/certificate workflows; P12 import/export; CMS profile parser; signing package engine.
- QR/TLS pairing and artifact transfer; installer packaging/signing.
- Real Apple-account API validation. Library unit tests do not prove credentials or live Apple access.
- Do not put .p8 material in browser storage or logs. Credentials currently exist only as an in-memory Rust type; no persistence/UI exists.

## Pairing specification
docs/PAIRING-PROTOCOL.md is design only: user-started listener, short-lived QR pairing, TLS 1.3, pinned peer identity, per-task approval, bounded chunk transfer, digest checks, cancellation, P12 return and iPhone-side validation. No transport is implemented.

## Architecture decision
Tauri 2 selected for the Linux/Windows shell. Rust remains the domain/service layer. Frontend assets are local. Sensitive operations belong in Rust/native services, never browser storage. See docs/decisions/0001-tauri-desktop-shell.md.

## Repository map
- apps/ios: native SwiftUI app.
- desktop/src/lib.rs: Rust domain core and public module exports.
- desktop/src/apple_api.rs: Apple JWT and read-only inventory client.
- desktop/app: Tauri desktop shell.
- .github/workflows/ios-build.yml: Simulator build, not IPA.
- .github/workflows/desktop-core.yml: Rust core checks.
- .github/workflows/desktop-app.yml: Linux/Windows shell executable build.
- .github/workflows/handoff-required.yml: requires HANDOFF.md update in every push/PR.
- docs/ARCHITECTURE.md, docs/PAIRING-PROTOCOL.md, docs/ROADMAP.md, docs/APPLE-API.md.
- docs/decisions/0001-tauri-desktop-shell.md: framework decision.

## Next milestones
1. Verify the Apple API client compiles, formats, lints and passes tests on Linux and Windows.
2. Add OS-native credential vault adapters (Linux Secret Service, Windows Credential Manager), with fail-closed behavior and no plaintext fallback.
3. Add secure Tauri commands and native account UI for multi-account connections; import .p8 only through a native file picker into OS vault, and call read-only inventory.
4. Add desktop key/CSR/certificate and interoperable password-protected P12 workflows.
5. Implement CMS profile parser/validator and complete signing packages.
6. Implement direct authenticated pairing and actual P12 return-to-iPhone, then independent validation and device-only Keychain persistence.
7. Add installer packaging, signing, SBOM, threat-model review and release hardening.

## Mandatory update protocol
Every implementation, bug fix, refactor, dependency, workflow, UI, architecture or documentation change must update HANDOFF.md in the same commit/PR. Update date, verified state, file map, CI evidence, limitations and next steps. Update README/ROADMAP when public status changes. CI enforces this.

Never mark a placeholder complete. Distinguish implemented, tested, Apple-account validated and physical-device validated. Simulator build is not an IPA. Desktop compilation is not an installer. Commit 522c453 added the desktop API client; commit 7d32888 formatted the new module and changed credential error tests to avoid Debug/PartialEq on secret-bearing values. Rustfmt then flagged three compact assertions in lib.rs; the current follow-up fixes them and removes an unused constant. Recheck latest Actions before reporting.
