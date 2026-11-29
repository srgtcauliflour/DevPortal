# DevPortal Architecture

## Product direction
DevPortal is an open-source, local-first Apple Developer account and signing toolkit with native iPhone, Linux and Windows clients. Desktop clients are full-featured products, not thin companion shells.

The goal is to manage Apple Developer signing setup away from a Mac: connect to Apple Developer services, manage devices and signing certificates/keys, create provisioning profiles, and obtain the P12 and mobile provisioning artifacts required for signing.

## Non-negotiable principles
1. **Apple is the only required external service.** Clients communicate directly with Apple's supported services and APIs. No DevPortal-hosted backend, third-party identity provider, hosted signing service, analytics service or mandatory cloud dependency.
2. **Bring your own credentials.** Each user imports and controls their own Apple API keys and signing identities. DevPortal has no central user account and does not pool credentials.
3. **Local-first storage.** Private keys, P12 files, API credentials and provisioning artifacts remain on the user's device unless explicitly exported or transferred. Secrets are encrypted at rest using platform-appropriate facilities and excluded from logs and source control.
4. **Multi-account by design.** Users can configure multiple App Store Connect API keys and label connections for the relevant account/team context. Permissions remain those granted by Apple.
5. **Full desktop capability.** Linux and Windows implement all supported Apple account, device, certificate, key, profile and signing-package workflows available in iPhone, plus operations iOS cannot safely or technically perform.
6. **Independent iPhone operation.** iPhone completes every supported workflow locally and directly against Apple. A desktop is never required merely because it is easier.
7. **No false parity claims.** Where Apple does not expose an operation through its public API, show the limitation and provide a clearly labelled Apple Developer website handoff where appropriate.

## iPhone
Use native iOS capabilities including CryptoKit, Security.framework, Keychain, Files and Share Sheet. Secure Enclave keys are non-exportable; use exportable software keys when a P12 identity must be moved.

The iPhone client must store multiple API connections securely, generate software P-256 keys and CSRs, request Apple certificates, import existing P12 identities, manage supported devices/App IDs, create and export provisioning profiles, validate signing associations, initiate desktop-only P12 work, receive the completed P12, independently validate it and save it in device-only Keychain.

iOS does not provide a general native API to export a Security.framework identity as PKCS#12. The optional paired desktop workflow fills this gap. Exportable software private keys may leave iPhone only after explicit per-task consent over an authenticated encrypted session. Secure Enclave keys remain non-exportable. The iPhone must receive and validate the resulting P12 before reporting success.

## Linux and Windows
Desktop clients are complete management environments and do not depend on iPhone being paired or online. They connect directly to Apple's API, support multiple account/team contexts, generate exportable keys and CSRs, request certificates, verify key/certificate matching, create password-protected P12 files, import and validate P12 identities, inspect CMS provisioning profiles, build signing packages and manage supported devices/App IDs. They accept authorised P12 tasks from iPhone and return the completed P12 artifact.

Use established cryptographic formats and primitives, strong password-based encryption, secure random generation and interoperability tests against OpenSSL and Apple tooling. Avoid custom cryptographic primitives. Minimise dependencies; no hosted third-party service is required.

## Cross-device transfer
Pairing is optional and never required for either client. The intended design is direct user-initiated TLS 1.3 with QR pairing, pinned device identity, matching authentication strings and per-task approval. No DevPortal relay or cloud account is permitted. iPhone receives the P12, verifies its digest and independently validates the identity before storing it. See [PAIRING-PROTOCOL.md](PAIRING-PROTOCOL.md).

## Apple API boundaries
Apple's API is authoritative for resources and operations it exposes. Clearly distinguish supported operations, role-restricted operations, website-only operations and code awaiting real-account validation.

## Build and distribution
- iPhone: Xcode project and GitHub Actions build workflow; signed IPA export is a later milestone.
- Desktop: native Linux and Windows release artifacts with automated tests on both platforms.
- No mandatory Mac for ordinary account, certificate, P12 and provisioning-profile management. Xcode-specific app compilation/signing may still require Apple's tooling or a user-supplied CI environment.