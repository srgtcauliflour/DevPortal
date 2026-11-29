# DevPortal — AI Handoff and Project State

> **Canonical pickup document.** Read this file before changing code. It is maintained for any AI assistant or human contributor who needs to continue the project without relying on chat history.
>
> **Last updated:** 2026-11-29  
> **Last verified implementation/CI baseline:** `84cafa1f2639f61fc10765cf552f8d108eef18be`  
> **Project:** [srgtcauliflour/DevPortal](https://github.com/srgtcauliflour/DevPortal)  
> **License:** Apache-2.0

## 1. Mission and product requirements

DevPortal is an open-source, local-first Apple Developer account and signing toolkit. It has three first-class clients:

- Native iPhone/iPad application.
- Full-featured Linux desktop application.
- Full-featured Windows desktop application.

The iPhone must work independently for every operation that iOS and Apple's supported APIs permit. It may optionally hand off a task to a paired PC when desktop capabilities are needed, notably creating a PKCS#12 (`.p12`) identity. **The completed P12 must be returned to the initiating iPhone**, independently validated there, and saved to device-only Keychain storage before the iPhone reports success.

The desktop applications are not thin companion shells. They must work independently without an iPhone and provide parity with all Apple operations available to the iPhone, plus desktop-only capabilities.

### Non-negotiable constraints

1. Apple services are the only required external service. No DevPortal-hosted backend, relay, identity provider, hosted signing service, telemetry service or mandatory cloud account.
2. Bring your own Apple credentials. Each user controls their own App Store Connect API keys and signing identities. No central DevPortal account.
3. Multi-account/team support, with each connection explicitly labelled and scoped to the Apple permissions it has.
4. Secrets stay local unless the user explicitly approves an export or transfer. Use platform secure storage. Never commit secrets or log credentials, private keys, passwords, P12 bytes or provisioning profile contents.
5. iPhone-to-desktop pairing is optional, direct and user initiated. Require authenticated encryption, device identity confirmation and per-task consent.
6. Secure Enclave private keys are non-exportable. A public CSR does not contain or reconstruct its private key.
7. Use established cryptographic implementations and formats. Do not invent cryptographic primitives or hand-roll the TLS/pairing protocol.
8. Never claim an Apple operation is supported unless the public API or tested workflow establishes it. Label website-only and permission-restricted actions honestly.
9. Maintain Linux and Windows support. Do not introduce a mandatory Mac requirement for ordinary account, certificate, P12 and provisioning workflows.
10. Apache-2.0 licensing applies; review every new dependency's license and maintenance/security posture.

## 2. Current verified state

### Repository and latest CI baseline

- Implementation baseline: `84cafa1f2639f61fc10765cf552f8d108eef18be`.
- Desktop workflow run [46206033495](https://github.com/srgtcauliflour/DevPortal/actions/runs/46206033495): **success** on both `ubuntu-latest` and `windows-latest`.
  - rustfmt check: passed.
  - Clippy: passed.
  - Rust tests: passed.
  - Release build: passed.
- iOS workflow run [46206033514](https://github.com/srgtcauliflour/DevPortal/actions/runs/46206033514): **success**.
  - XcodeGen project generation: passed.
  - iOS Simulator build: passed.
  - This is not a signed IPA and does not prove real-account Apple API behaviour or physical-device installation.

These are the CI results for the implementation baseline above. Always re-check the live main SHA and latest workflow runs before making claims about current CI or implementation status.

### iPhone implementation

Location: `apps/ios/DevPortal/`

Implemented in the current repository:

- SwiftUI app scaffold and navigation.
- Multiple App Store Connect account connections.
- User import of `.p8` API private keys; key material stored in device-only Keychain.
- On-device ES256 JWT generation and direct App Store Connect API GET requests.
- Read-only inventory for devices, certificates, provisioning profiles and Bundle IDs, including pagination.
- P-256 software private key generation and PKCS#10 CSR generation; private key remains in device-only Keychain and CSR export excludes the private key.
- Apple Development/Distribution certificate creation API flow; returned certificate public key is matched to the local private key.
- Import of password-protected P-256 EC P12 identities; validates certificate/private-key match and stores the imported P12 in device-only Keychain. Password is not persisted.
- Creation and persistence of iOS Development and Ad Hoc provisioning profiles using selected App ID, certificate and registered devices.
- Signing package ZIP builder combining an imported P12, saved profile and password-free manifest. It checks profile expiry/device association and compares the P12 certificate fingerprint to the Apple certificate record.

Important limitations:

- P12 export from an iPhone-generated software key is not implemented. iOS does not provide a general native API for exporting a Security.framework identity as PKCS#12. Desktop P12 generation is the planned bridge.
- Secure Enclave identities cannot be exported or used in the iPhone-key-export handoff.
- Real Apple-account validation of certificate/profile flows is still outstanding.
- CMS profile payload parsing and full installability validation remain outstanding.
- Simulator CI is not a signed/installable IPA workflow.

Useful source files:
- `AccountStore.swift`, `AccountConnection.swift`, `AddAccountView.swift`
- `AppStoreConnectClient.swift`, `KeychainVault.swift`
- `CertificateSigningRequest.swift`, `SigningKeyStore.swift`, `CSRView.swift`
- `IssuedCertificateStore.swift`, `CertificateKeyMatcher.swift`
- `PKCS12IdentityImporter.swift`, `ImportedIdentityStore.swift`
- `ProvisioningModels.swift`, `ProvisioningView.swift`, `ProvisioningProfileStore.swift`
- `ZIPArchiveBuilder.swift`, `SigningPackageView.swift`

### Desktop implementation

Location: `desktop/`

Implemented:

- Rust 2021 platform-neutral core crate: `desktop/Cargo.toml`, `desktop/src/lib.rs`.
- Typed task identifier validation.
- P12 task lifecycle states with guarded transitions. A task cannot become completed until the returned artifact reaches the iPhone validation state.
- Metadata validation for SHA-256 fingerprint syntax and non-zero maximum transfer size.
- Unit tests covering safe task IDs, rejected path/control characters, valid task progression, prohibited validation bypass, terminal states and output expectation validation.
- Linux and Windows CI workflow: `.github/workflows/desktop-core.yml`.

Not implemented yet:

- Desktop GUI/application shell.
- Apple API client and multi-account UI.
- OS credential vault integrations.
- Desktop key generation, CSR, certificate issuance and certificate/key matching.
- PKCS#12 import/export implementation.
- CMS provisioning profile parser/validator.
- Full signing package workflows.
- Pairing listener, TLS identity, QR pairing, task transport or artifact transfer.

The current Rust crate is only a domain foundation. Do not describe DevPortal as a working desktop app yet.

### Pairing protocol specification

Location: `docs/PAIRING-PROTOCOL.md`

This is a design specification, not implemented transport code. It defines:

- User-started local listener and short-lived QR pairing.
- TLS 1.3, pinned desktop identity and matching authentication string.
- Per-task approval; pairing alone does not authorise private-key export.
- Two workflows:
  - iPhone software key: explicit user consent to transfer an exportable software key; desktop packages it with the matching Apple certificate; P12 returns to iPhone.
  - Desktop-generated key: desktop retains/generates its own key, obtains a matching certificate and returns the P12.
- Bounded, chunked artifact transfer and whole-file digest checks.
- Independent P12 validation and Keychain persistence on iPhone.
- No DevPortal relay or cloud account.

Critical cryptographic distinction: sending a CSR from iPhone is not enough for desktop to create a P12 matching the iPhone key. The private key itself must be transferred with explicit consent, or the desktop must generate and retain the key. Secure Enclave keys can never be transferred.

## 3. Repository map

- `apps/ios/` — native iOS app and XcodeGen project.
- `desktop/` — Rust cross-platform domain core (desktop GUI not yet started).
- `.github/workflows/ios-build.yml` — iOS simulator build.
- `.github/workflows/desktop-core.yml` — Linux/Windows Rust checks.
- `.github/workflows/handoff-required.yml` — CI guard requiring HANDOFF.md to change with every push/PR change.
- `docs/ARCHITECTURE.md` — product and platform architecture.
- `docs/PAIRING-PROTOCOL.md` — iPhone/desktop handoff protocol design.
- `docs/ROADMAP.md` — milestone checklist.
- `SECURITY.md` — security reporting and handling policy.
- `LICENSE` — Apache-2.0.
- `README.md` — public project overview and contributor entry points.
- `HANDOFF.md` — canonical AI/contributor pickup guide and update protocol.

## 4. Recommended next work

### Next milestone A — Desktop GUI foundation

1. Choose and document a cross-platform GUI architecture that produces native Linux and Windows builds. Keep the existing Rust core as the domain layer.
2. Add a minimal but real desktop application shell, app metadata, navigation and packaging/build workflows for both OSes.
3. Add architecture decision record(s) explaining framework and dependency choices, including licensing.
4. Keep UI code separate from domain logic. Add tests and ensure Linux/Windows CI remains green.

A Tauri 2 shell with Rust core is a candidate, not a locked decision. Evaluate OS vault support and packaging requirements before committing.

### Milestone B — Desktop Apple account layer

1. Reuse the existing App Store Connect API contract and JWT behaviour where appropriate.
2. Add multi-account connection management and direct Apple API requests.
3. Store `.p8` material in OS-native secure storage (Linux Secret Service/libsecret; Windows Credential Manager/DPAPI).
4. Never sync credentials to the iPhone by default. Keep API credentials local to the client making the Apple API call.
5. Test pagination, permissions, malformed responses, expiry and API errors.

### Milestone C — Desktop cryptographic signing workflows

1. Use established libraries for P-256 key generation, CSR, certificate parsing and PKCS#12 packaging.
2. Create password-protected P12 from a matching exportable software private key and Apple-issued certificate.
3. Import and validate P12 identities.
4. Interoperate with OpenSSL and Apple tooling; test malformed inputs, wrong passwords, certificate mismatch, expiry and resource limits.
5. Keep keys in OS secure storage where practical. Temporary task keys should be erased after completion/cancellation unless the user chooses to retain them.

### Milestone D — iPhone-initiated P12 round trip

1. Implement authenticated QR-based pairing, user confirmation and direct encrypted session.
2. Implement versioned task messages, expiry, replay protection, bounded chunk transfer and cancellation.
3. Require explicit approval for each sensitive action, especially exporting an iPhone software private key.
4. Desktop packages P12 and sends the actual P12 bytes back to the requesting iPhone.
5. iPhone imports the returned P12 with a user-entered password, verifies the certificate fingerprint and key match, verifies expected identity and validity, then stores the P12 in device-only Keychain.
6. Mark the task complete only after iPhone validation and persistence succeed.
7. Test disconnects, retries, partial transfers, wrong peer, tampering, expiry and cleanup.

### Milestone E — Apple operations and profile validation

- Verify supported endpoints against current official Apple documentation.
- Implement device registration and status operations only where public APIs support them.
- Provide clear Developer website handoff for unsupported actions.
- Parse and validate CMS provisioning profiles, bundle identifiers, entitlements, certificates, devices and expiry.
- Validate actual account/team permissions and real-device installability.

### Milestone F — quality and release

- Shared test fixtures and protocol compatibility tests.
- Threat model and independent security review.
- Linux/Windows release artifacts and iOS signed IPA pipeline where signing material is configured.
- SBOM, reproducible builds, dependency/license audit, accessibility and user documentation.

## 5. Mandatory update protocol — keep this file current

**Every implementation change must update this handoff in the same commit or pull request.** This includes code, tests, dependencies, architecture, API behaviour, UI, security, workflows, release packaging and documentation changes.

Before finishing any task:

1. Update the **Current verified state** section with what actually changed. Name files/modules and distinguish implemented, tested, partially implemented and planned.
2. Update CI run links/results only after checking the actual latest workflow status. Do not mark a check green because it was merely queued or started.
3. Update **Repository map** when files or project layout change.
4. Reorder/update **Recommended next work** to reflect the new best next milestone.
5. Update `docs/ROADMAP.md` checkboxes consistently. A task is complete only when its implementation exists and relevant tests/checks pass.
6. Update `README.md` when user-facing setup, supported features, limitations, platform status or contribution instructions change.
7. Update `docs/ARCHITECTURE.md` and/or `docs/PAIRING-PROTOCOL.md` when design or security decisions change.
8. Add migration notes for breaking changes and record new dependency/license decisions.
9. Keep the implementation/CI baseline above tied to the commit whose checks were actually inspected. Report the final documentation commit separately in the work summary.
10. In the final handoff summary, report the commit SHA, changed files, tests run and any unverified work.

A GitHub Actions guard at `.github/workflows/handoff-required.yml` checks that every push and pull request includes a HANDOFF.md change. This catches omissions in CI; it cannot prevent someone with direct repository write access from bypassing normal review or disabling the workflow. Keep branch protections enabled where practical.

Do not claim this document is continuously self-updating. It is kept current by the contributor/AI completing each change and is checked automatically in GitHub Actions.

## 6. Instructions for the next AI/contributor

- Start by reading `HANDOFF.md`, `README.md`, `docs/ROADMAP.md`, `docs/ARCHITECTURE.md`, `docs/PAIRING-PROTOCOL.md` and `SECURITY.md`.
- Inspect the live repository branch and current commit; this document can become stale if someone bypasses the update protocol.
- Inspect the relevant source and workflows before editing. Do not assume the status described here is still current.
- Use direct, reviewable commits/PRs and keep the user informed of material milestones.
- Run the relevant tests and CI. Fix regressions rather than leaving red workflows.
- Never request, expose or commit the user's Apple signing assets, API keys, P12 passwords or private keys.
- Do not generate fake Apple credentials, pretend to validate a real Apple account, or call a simulator build an installable IPA.
- Preserve the product constraints in section 1.
