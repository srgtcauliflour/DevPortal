# Roadmap

## M0 — Open-source foundation
- [x] Apache 2.0 license and public repository.
- [x] Local-first, bring-your-own-Apple-credentials model.
- [x] Multi-account and multi-team connection model.
- [x] Define iPhone standalone capability boundaries.
- [x] Publish cross-platform architecture and security model.

## M1 — Native iPhone account and inventory foundation
- [x] SwiftUI navigation and account connection list.
- [x] Keychain-backed API key import and deletion.
- [x] On-device ES256 JWT generation.
- [x] Direct App Store Connect API client.
- [x] Read-only devices, certificates, profiles and Bundle ID inventory.
- [ ] Validate against a real Apple Developer account and permission configurations.
- [ ] Improve pagination, API error mapping and account health indicators.

## M2 — iPhone certificate and key toolkit
- [x] Generate P-256 software private keys on-device.
- [x] Build PKCS#10 certificate signing requests on-device.
- [x] Store generated private keys in device-only Keychain items.
- [x] Export CSR without exporting the private key.
- [x] Request Apple Development and Distribution certificates.
- [x] Verify returned certificate public key against the local private key.
- [x] Import existing password-protected P12 files and validate P-256 identity/key matching.
- [ ] Password-protected P12 export on iPhone where safely supported by native APIs.
- [ ] Desktop P12 export for exportable software-key identities, with OpenSSL interoperability tests.
- [x] Store imported P12 data in device-only Keychain; never persist its password.
- [x] Document that Secure Enclave private keys cannot be exported.

## M3 — Provisioning and signing packages
- [x] iPhone UI to select App ID, matching certificate and registered devices.
- [x] Create iOS Development and Ad Hoc profiles through App Store Connect API.
- [x] Retrieve and export returned .mobileprovision files.
- [x] Persist profile metadata and signed profile bytes in device-only Keychain.
- [x] Retain App ID, certificate and device associations for saved profiles.
- [ ] Parse CMS-signed profile payload and validate embedded App ID and device coverage.
- [ ] Real-account validation of profile creation and installability.
- [x] Build ZIP package with password-protected P12, profile and password-free manifest.
- [x] Check profile expiry and registered-device association before packaging.
- [x] Verify P12 certificate fingerprint against selected Apple certificate record.

## M4 — Device and identifier management
- [ ] Register devices through supported Apple APIs.
- [ ] List devices and reflect enabled/disabled status.
- [ ] Manage App IDs and supported capabilities.
- [ ] Clearly identify Apple operations that require the Developer website.

## M5 — Linux and Windows full-featured desktop clients
- [x] Create cross-platform Rust core crate and Linux/Windows CI foundation.
- [x] Define P12 task lifecycle with validation-before-completion.
- [ ] Establish desktop application UI shell.
- [ ] Direct App Store Connect API client and multi-account/team management.
- [ ] Local encrypted credential vault and secure secret-entry flows.
- [ ] Generate and retain exportable software private keys and CSRs.
- [ ] Request certificates, match them to local keys and create password-protected P12 files.
- [ ] Import, inspect, validate and export existing P12 identities.
- [ ] Create, inspect, validate and export provisioning profiles.
- [ ] Register/manage devices and App IDs where Apple APIs permit.
- [ ] Build and validate complete signing packages.
- [ ] Feature parity with iPhone for all supported Apple operations.
- [ ] Desktop-only workflows for operations blocked by iOS security/API limits.
- [ ] No mandatory daemon, hosted backend, DevPortal account or third-party service.

## M6 — Secure iPhone ↔ desktop task handoff
- [x] Specify direct pairing, authenticated transport and user approval model.
- [x] Specify P12 task input, output, validation and return-to-iPhone requirements.
- [ ] Implement local-network QR pairing and authenticated session.
- [ ] Implement task protocol and bounded, resumable artifact transfer.
- [ ] Implement iPhone exportable-key handoff with per-task consent.
- [ ] Implement desktop P12 creation and P12 return to iPhone.
- [ ] Validate returned P12 independently on iPhone and store in device-only Keychain.
- [ ] Add optional VPN-friendly remote pairing without a hosted relay.

## M7 — Shared platform and release quality
- [ ] Shared API models, validation rules and test fixtures across clients.
- [ ] Threat-model review and independent cryptographic review.
- [ ] Automated tests for ZIP, CMS, PKCS#12, pairing and certificate/profile matching.
- [ ] Reproducible builds, signed releases and SBOM.
- [ ] Localization, accessibility and user documentation.