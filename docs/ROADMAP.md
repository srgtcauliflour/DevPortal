# Roadmap

## M0 — Open-source foundation
- [x] Confirm local-first, independent-client direction.
- [x] Define bring-your-own-credentials and multi-team account model.
- [x] Define iPhone standalone capability boundaries.
- [x] Add iOS project generation and simulator CI workflow.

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
- [x] Associate issued certificate records with local signing-key and account references.
- [x] Submit certificate creation requests and retrieve issued certificates (real-account validation pending).
- [x] Import existing password-protected P12 files and validate P-256 identity/key matching.
- [ ] Password-protected P12 export and interoperability tests.
- [x] Store imported P12 data in device-only Keychain; never persist its password.
- [x] Use exportable software-key material for CSR issuance; Secure Enclave key export remains intentionally unsupported.

## M3 — Provisioning and signing packages
- [x] iPhone UI to select App ID, matching certificate and registered devices.
- [x] Create iOS Development and Ad Hoc profiles through App Store Connect API.
- [x] Retrieve and export the returned .mobileprovision file.
- [x] Persist profile metadata and signed profile bytes in device-only Keychain.
- [x] Retain App ID, certificate and device associations for each saved profile.
- [ ] Parse CMS-signed profile payload and validate embedded App ID and device coverage.
- [ ] Real-account validation of profile creation and installability.
- [x] Build ZIP package with password-protected P12, profile and password-free manifest.
- [x] Check profile expiry and registered-device association before packaging.
- [x] Verify the P12 certificate fingerprint against the certificates selected for the profile.

## M4 — Device and identifier management
- [ ] Register/list/update device status.
- [ ] App IDs and supported capabilities.
- [ ] Website handoff for device removal and unsupported operations.

## M5 — Linux and Windows foundations
- [ ] Desktop shell and local vault adapters.
- [ ] Direct App Store Connect API integration.
- [ ] Shared domain validation and contract tests.
- [ ] No mandatory desktop daemon.

## M6 — Optional companion and CI handoff
- [ ] Opt-in secure pairing.
- [ ] Optional desktop filesystem/Xcode/CI handoff.
- [ ] VPN-friendly remote connectivity.
- [ ] No cloud account requirement.

## M7 — Release quality
- [ ] Threat-model review.
- [ ] Reproducible builds, signed releases and SBOM.
- [ ] Localization, accessibility and user documentation.
