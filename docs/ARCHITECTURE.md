# DevPortal Architecture

DevPortal is a local-first Apple Developer account and signing toolkit with independent iPhone, Linux and Windows clients.

## Non-negotiable principles
1. Apple is the only required external service. No DevPortal backend, identity provider, hosted signing service, analytics or mandatory cloud dependency.
2. Bring your own Apple credentials; no central DevPortal account.
3. Private keys, P12 files, API credentials and provisioning artifacts stay local unless explicitly exported or transferred.
4. Support multiple App Store Connect connections and team contexts.
5. Linux and Windows implement supported Apple operations available on iPhone, plus desktop-only capabilities.
6. iPhone completes every workflow permitted by iOS and Apple's APIs independently.
7. Identify website-only and role-restricted Apple operations honestly.

## iPhone
Use CryptoKit, Security.framework, Keychain, Files and Share Sheet. Secure Enclave keys are non-exportable. The iPhone manages API connections, software P-256 keys and CSRs, certificates, imported P12 identities, supported devices/App IDs, provisioning profiles and signing packages. Returned PC-generated P12 files must be independently validated and saved in device-only Keychain.

## Linux and Windows
Desktop clients are complete management environments and do not depend on iPhone pairing. They connect directly to Apple's API, support multiple teams, generate exportable keys and CSRs, request certificates, verify key/certificate matching, create password-protected P12 files, inspect CMS profiles and build signing packages.

The desktop shell is Tauri 2 with a Rust domain/service layer and local static frontend. The current shell has navigation only; Apple APIs and credential storage are not connected. See docs/decisions/0001-tauri-desktop-shell.md.

## Cross-device transfer
Pairing is optional and direct: user-initiated TLS 1.3, QR identity confirmation, pinned peer identity and per-task approval. No relay or cloud account. iPhone receives the P12, verifies digest and identity, then persists it in device-only Keychain. See docs/PAIRING-PROTOCOL.md.

## Build and distribution
iPhone Actions currently builds Simulator only, not a signed IPA. Desktop Actions builds Linux and Windows executables; installer packaging is a later milestone.
