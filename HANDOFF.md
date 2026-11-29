# DevPortal — AI Handoff and Project State

Canonical pickup document. Read before changing code. Maintained for any AI assistant or contributor continuing the project without chat history.

Last updated: 2026-11-29
Current desktop-shell CI: Linux Tauri executable build passed (run 46207825572); Windows failed because the ICO generated in the first icon repair used PNG-compressed icon frames rejected by Windows RC.EXE (RC2176). A classic DIB-format ICO has now replaced it; the next Windows build is pending.
Previous verified implementation baseline: acfc027b3eb5771d01e8c16bed552a55255bf883 (Linux Tauri executable, Rust core, iOS Simulator and handoff guard passed; Windows Tauri build failed on ICO format)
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
Implemented: Rust domain core in desktop/src/lib.rs; safe task IDs; P12 lifecycle state machine requiring iPhone validation before completion; SHA-256 and transfer-size metadata validation; unit tests; Tauri 2 shell in desktop/app with local static UI and navigation for accounts, inventory, certificates, profiles, signing and pairing. Capability allowlist currently only core:default. No filesystem, shell, network or credential permissions. Desktop Actions workflow builds Linux and Windows executables.

Not implemented: Apple API/JWT client; account/team management; Linux Secret Service or Windows Credential Manager integration; key/CSR/certificate workflows; P12 import/export; CMS profile parser; signing package engine; QR/TLS pairing and artifact transfer; installer packaging/signing. The UI is a shell, not working account/signing functionality.

## Pairing specification
docs/PAIRING-PROTOCOL.md is design only: user-started listener, short-lived QR pairing, TLS 1.3, pinned peer identity, per-task approval, bounded chunk transfer, digest checks, cancellation, P12 return and iPhone-side validation. No transport is implemented.

## Architecture decision
Tauri 2 selected for the Linux/Windows shell. Rust remains the domain/service layer. Frontend assets are local. Sensitive operations belong in Rust/native services, never browser storage. See docs/decisions/0001-tauri-desktop-shell.md.

## Repository map
- apps/ios: native SwiftUI app.
- desktop/src/lib.rs: Rust domain core.
- desktop/app: Tauri desktop shell.
- .github/workflows/ios-build.yml: Simulator build, not IPA.
- .github/workflows/desktop-core.yml: Rust core checks.
- .github/workflows/desktop-app.yml: Linux/Windows shell executable build.
- .github/workflows/handoff-required.yml: requires HANDOFF.md update in every push/PR.
- desktop/app/src-tauri/icons/icon.png and icon.ico: original DevPortal desktop application icon assets.
- docs/ARCHITECTURE.md, docs/PAIRING-PROTOCOL.md, docs/ROADMAP.md.
- docs/decisions/0001-tauri-desktop-shell.md: framework decision.

## Next milestones
1. Verify Windows Tauri build with the corrected classic DIB ICO; fix any remaining errors until both desktop platforms are green.
2. Add desktop Apple API client, shared API models, multi-account/team UI and permission/error handling.
3. Add OS-native vault adapters; fail closed if unavailable, with no plaintext fallback.
4. Implement desktop P-256 key/CSR/certificate and interoperable password-protected PKCS#12 workflows.
5. Implement CMS profile parser/validator and complete signing packages.
6. Implement direct authenticated pairing and actual P12 return-to-iPhone, then independent validation and device-only Keychain persistence.
7. Add installer packaging, signing, SBOM, threat-model review and release hardening.

## Mandatory update protocol
Every implementation, bug fix, refactor, dependency, workflow, UI, architecture or documentation change must update HANDOFF.md in the same commit/PR. Update date, verified state, file map, CI evidence, limitations and next steps. Update README/ROADMAP when public status changes. CI enforces this.

Never mark a placeholder complete. Distinguish implemented, tested, Apple-account validated and physical-device validated. Simulator build is not an IPA. Desktop compilation is not an installer. Latest CI on acfc027: Linux Tauri executable passed and artifact uploaded; Windows Tauri failed with RC2176 on the ICO format. Desktop Core, iOS Simulator and handoff guard passed. Corrected DIB ICO is committed in the next repair; do not claim Windows green until the new run passes.

## Instructions to next contributor
Read HANDOFF, README, ROADMAP, ARCHITECTURE, PAIRING-PROTOCOL, SECURITY and the desktop ADR. Fetch current main and latest Actions before edits. Preserve no-hosted-service and multi-client requirements. Keep sensitive operations in Rust/native secure APIs. Add security tests. Update this file and verify CI before reporting success.
