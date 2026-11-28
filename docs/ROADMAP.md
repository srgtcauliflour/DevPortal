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
- [ ] Persist key metadata and associate keys with issued Apple certificates.
- [ ] Submit certificate creation requests and retrieve issued certificates.
- [ ] Password-protected P12 export/import and interoperability tests.
- [ ] Distinguish exportable software keys from non-exportable Secure Enclave keys.

## M3 — Provisioning and signing packages
- [ ] Development and Ad Hoc profile creation.
- [ ] Profile download, decode and validation.
- [ ] ZIP package builder; manifest contains no passwords.
- [ ] Expiration and device coverage checks.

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
