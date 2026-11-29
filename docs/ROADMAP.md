# Roadmap

## M0 — Open-source foundation
- [x] Apache 2.0 license and public repository.
- [x] Local-first BYO Apple credentials, multi-account model and architecture.

## M1 — Native iPhone account and inventory
- [x] SwiftUI app, multiple API connections, device-only Keychain storage.
- [x] On-device ES256 JWT and direct App Store Connect client.
- [x] Read-only devices, certificates, profiles and Bundle ID inventory.
- [ ] Real Apple-account validation and permission coverage.

## M2 — iPhone keys and certificates
- [x] P-256 software keys, PKCS#10 CSR and device-only Keychain.
- [x] Apple Development/Distribution certificate requests and key matching.
- [x] Password-protected P12 import and validation.
- [x] Desktop P12 export with strict round-trip key/certificate validation (Apple-platform interoperability test pending).
- [x] Document Secure Enclave non-exportability.

## M3 — Provisioning and signing packages
- [x] Development and Ad Hoc profile creation and secure persistence.
- [x] ZIP signing package with profile, P12 and password-free manifest.
- [ ] CMS profile parsing and real-account installability validation.

## M4 — Device and identifier management
- [ ] Register devices and manage App IDs where Apple APIs permit.

## M5 — Linux and Windows desktop
- [x] Rust core and Linux/Windows CI.
- [x] P12 task lifecycle with validation-before-completion.
- [x] Tauri 2 shell and Linux/Windows executable builds.
- [x] Rust App Store Connect ES256 authentication and read-only inventory client.
- [x] Native Secret Service / Windows Credential Manager adapter.
- [x] Native .p8 file picker, credential validation and OS-vault import command.
- [x] Multiple labelled Apple API connections with local non-secret metadata.
- [x] Read-only desktop inventory UI for devices, certificates, Bundle IDs and profiles.
- [ ] Live Apple-account validation and interactive OS-vault session testing.
- [ ] Multi-account editing/connection health, account permission diagnostics.
- [x] Generate exportable P-256 software keys and PKCS#10 CSRs; keep private keys in a separate native OS-vault namespace.
- [x] Apple iOS Development/Distribution certificate issuance request and returned certificate-to-key matching (CI/live-account validation pending).
- [x] Password-protected desktop P12 creation with strict round-trip key/certificate verification and native save dialog (CI/interoperability validation pending).
- [x] Direct desktop P12 handoff server with TLS 1.3, ephemeral certificate pin, one-time token and bounded payload.
- [ ] CMS profile parsing and complete signing packages.
- [ ] Feature parity with iPhone for supported Apple operations.
- [ ] No mandatory backend, daemon or third-party service.

## M6 — Secure iPhone ↔ desktop handoff
- [x] Pairing protocol and P12 return requirements specified.
- [x] Direct TLS 1.3 one-shot pairing with manual host/port/token/fingerprint entry (QR UX pending).
- [x] Desktop-created P12 transfer to iPhone without transferring Apple API credentials.
- [x] iPhone validates P12 digest, certificate fingerprint and P-256 key/certificate match before device-only Keychain storage (physical-device validation pending).
- [ ] iPhone-originated software-key export with explicit per-task consent.

## M7 — Release quality
- [ ] Shared API models, security review, interoperability tests, signed releases, SBOM and accessibility.


## M6.5 — Packaged DevPortal Private Network (design approved; implementation not started)
- [x] Define no-relay remote-access requirements, platform constraints, overlay scope and failure modes.
- [x] Specify bundled iOS Network Extension and Linux/Windows tunnel integration.
- [x] Validate BoringTun 0.7.1 against an independent Linux kernel WireGuard peer for a 193.83-second sustained session, including timer updates and the 120-second rekey boundary (single Linux configuration; platform integration and other network conditions remain unvalidated).
- [ ] Build Linux TUN adapter and narrowly scoped privileged helper/service.
- [ ] Bundle Windows signed virtual adapter/driver and elevated installer flow.
- [ ] Add iOS Packet Tunnel Provider extension, entitlement and scoped DevPortal route.
- [ ] Add device pairing, peer keys, QR/short-auth verification, peer revocation and lifecycle UI.
- [ ] Add explicit public endpoint/router mapping setup and reachability diagnostics.
- [ ] Transfer P12 over the overlay with existing app-level task authorization and validation.
- [ ] Validate remote cellular-to-desktop transfer on physical iPhone and test CGNAT/blocked-UDP failure cases.
