# DevPortal Architecture

## Product direction

DevPortal is an open-source, local-first Apple Developer account and signing toolkit with native iPhone, Linux and Windows clients. The desktop clients are full-featured products, not thin companions or remote-control shells.

The goal is to manage Apple Developer signing setup while away from a Mac: connect to Apple Developer services, manage devices and signing certificates/keys, create provisioning profiles, and obtain the P12 and mobile provisioning artifacts required for signing.

## Non-negotiable principles

1. **Apple is the only required external service.** Clients communicate directly with Apple's supported services and APIs. No DevPortal-hosted backend, third-party identity provider, hosted signing service, analytics service, or mandatory cloud dependency.
2. **Bring your own credentials.** Each user imports and controls their own Apple API keys and signing identities. DevPortal has no central user account and does not pool credentials across users.
3. **Local-first storage.** Private keys, P12 files, API credentials and provisioning artifacts remain on the user's device unless the user explicitly exports or transfers them. Secrets must be encrypted at rest using platform-appropriate facilities and excluded from logs, telemetry and source control.
4. **Multi-account by design.** Users can configure multiple App Store Connect API keys and label connections for the relevant account/team context. API permissions remain those granted by Apple.
5. **Full desktop capability.** Linux and Windows clients implement all supported Apple account, device, certificate, key, profile and signing-package workflows available in the iPhone app, plus operations that iOS cannot safely or technically perform.
6. **Independent iPhone operation.** The iPhone app completes every supported workflow locally and directly against Apple. A desktop computer is never required merely because it is easier to implement there.
7. **No false parity claims.** Where Apple does not expose an operation through its public API, show the limitation and provide a clearly labelled Apple Developer website handoff where appropriate.

## Capability split

### iPhone

Use native iOS capabilities: Secure Enclave where non-exportability is desirable, exportable software keys where signing-package export is required, CryptoKit, Security.framework, Keychain, Files and Share Sheet.

The iPhone client should:
- Store multiple App Store Connect API connections and their private API keys in device-only Keychain.
- Generate software P-256 keys and CSRs on-device.
- Request Apple certificates and verify the issued public key matches the local key.
- Import existing password-protected P12 identities.
- Register and inspect devices and App IDs when supported by Apple's APIs.
- Create, inspect, save and export provisioning profiles.
- Validate certificate/profile associations and create signing packages where required identity material is available.

iOS does not provide a general native API to export a Security.framework identity as a PKCS#12 blob. Do not assume a Keychain identity can always be exported as P12. Secure Enclave private keys are intentionally non-exportable. The iPhone may export a P12 that it imported, but creating a P12 from a newly generated key requires a separately implemented and reviewed export path; the desktop client is the guaranteed route for this capability.

### Linux and Windows

The desktop client is a complete management environment and must not depend on the iPhone being paired or online.

It should:
- Connect directly to Apple's App Store Connect API using the user's API key.
- Provide multi-account/team context and the same management screens and workflows as iPhone.
- Generate exportable software private keys and CSRs locally.
- Request certificates, match them to local keys, and create password-protected P12 files.
- Import and validate P12 identities, including certificate/private-key matching.
- Create, decode, inspect and validate provisioning profiles and their CMS-signed payloads.
- Build signing packages and verify profile UUID, expiry, App ID, team, device coverage and embedded developer certificate matching.
- Provide secure local storage using native OS facilities and an encrypted vault on Linux.
- Offer complete artifact export and backup controls.

The P12 implementation must use established cryptographic primitives and formats, strong password-based encryption, safe random-number generation, and interoperability tests against OpenSSL and Apple tooling. Avoid custom cryptographic primitives. A vendored library is not a hosted service, but minimise dependencies and keep the workflow self-contained.

## Cross-device transfer

Pairing is optional and must never be required for either client to function. If implemented, transfer should be end-to-end encrypted, user-initiated, authenticated by an explicit pairing ceremony, and limited to the selected artifact. Never silently synchronise private keys or API credentials.

## Apple API boundaries

Apple's API is authoritative for account resources and operations it exposes. Some actions may remain website-only or have role/permission restrictions. DevPortal must distinguish:
- Supported and completed through Apple's API.
- Supported only with a specific Apple role or account configuration.
- Not exposed by Apple's public API and requiring a website handoff.
- Implemented locally but awaiting real-account validation.

## Build and distribution

- iPhone: Xcode project and GitHub Actions build workflow; signed IPA export is a later milestone.
- Desktop: native Linux and Windows release artifacts, with automated tests on both platforms.
- No mandatory Mac for ordinary account, certificate, P12 and provisioning-profile management. Xcode-specific app compilation/signing may still require Apple's tooling or a user-supplied CI environment.
