# Architecture

## Independent clients
Native iOS, Linux and Windows are peer clients. Shared domain rules are documented here and implemented natively. The optional desktop companion handles only workflows that genuinely need desktop integration; it is not a mandatory proxy or system of record.

## Capability model
- App Store Connect API: direct HTTPS from each client.
- JWT signing: local to each client using its own secure key storage.
- CSR/private-key generation: local to each client.
- P12 packaging: local where interoperable PKCS#12 export is supported and tested.
- Profile download/inspection and ZIP bundle creation: local.
- Xcode build/archive/export: requires macOS/Xcode; iPhone cannot replace this. Optional handoff to a Mac or CI runner.
- Website-only Apple actions: clearly link to Apple.

## iPhone standalone
SwiftUI app; Keychain for API keys; CryptoKit/Security for supported cryptographic operations; direct Apple API requests; document picker/share sheet for exports. A P12-compatible signing identity requires an exportable software private key. Secure Enclave keys are non-exportable and cannot be represented as a P12 private key.

## Multi-account model
A local profile may contain multiple API connections. Each has an immutable local ID, user label, Issuer ID, Key ID, secure-vault reference, team contexts, permission snapshot and last validation time. Every resource is scoped to a connection/team pair. Duplicate device names or Bundle IDs across teams must never collide. Confirm the selected team before destructive actions.

## Optional pairing
Pairing is opt-in. Clients authenticate with a short-lived one-time code and encrypted channel. Desktop service binds to loopback by default. Remote use requires explicit LAN/VPN configuration and TLS. Never expose an unauthenticated signing endpoint publicly.

## Sync
No sync by default. Optional peer sync transfers only selected metadata or encrypted backups. Private keys and API keys are excluded unless the user explicitly chooses an encrypted backup/restore workflow.
