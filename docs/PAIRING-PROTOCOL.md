# iPhone ↔ Desktop Pairing and P12 Handoff

## Status
Status: first desktop-created P12 return path is implemented in code. It uses manual peer-detail entry rather than QR and is awaiting CI and physical iPhone validation. iPhone-originated key export and remote/VPN pairing remain future work.

## Goals
- Let the iPhone initiate desktop-only P12 operations and receive the completed P12 bytes.
- Keep iPhone, Linux and Windows clients independently usable.
- Require no hosted DevPortal service, cloud relay, account, analytics endpoint or mandatory third-party service.
- Transfer only selected task inputs and outputs, with explicit approval.

## Supported workflows

### A. iPhone-created key, desktop packaging
1. User generates an exportable P-256 software key and CSR on iPhone.
2. iPhone explains that the private key will leave the device for this task and requires explicit consent.
3. iPhone sends the key representation and CSR to the paired desktop over the authenticated encrypted session.
4. Prefer submitting the CSR to Apple's App Store Connect API directly from iPhone, avoiding transfer of Apple API credentials.
5. Desktop verifies the Apple-issued certificate public key matches the received private key and creates a password-protected PKCS#12 identity.
6. Desktop returns the actual P12 bytes to iPhone over the same authenticated session.
7. iPhone parses the returned P12 using the user's password, verifies private-key/certificate matching and expected fingerprint, then saves it in device-only Keychain.
8. iPhone reports success only after validation and secure persistence complete.

### B. Desktop-created key and certificate
1. iPhone initiates a P12 task and selects the Apple account/team context and certificate type.
2. Desktop generates an exportable software key and CSR locally.
3. The CSR is submitted to Apple using the desktop's explicitly selected Apple API connection, or returned to iPhone for direct submission.
4. Desktop verifies the issued certificate matches its private key and creates the password-protected P12.
5. Desktop returns the P12 bytes to iPhone.
6. iPhone validates, stores and associates the identity with the relevant account and certificate record.

Desktop retains its key copy only if the user explicitly chooses to keep it. Temporary task material is deleted after successful return by default.

## Pairing and transport
### Local network
- Desktop listener is off by default and started only by user action.
- Desktop displays a short-lived QR code containing protocol version, desktop public-key fingerprint, one-time pairing nonce, local endpoint candidates and expiry. No credentials or signing material appear in the QR code.
- iPhone connects directly to desktop using TLS 1.3 and pins the identity fingerprint from the QR payload.
- Both devices display a short authentication string derived from the authenticated session transcript; the user confirms the strings match.
- Desktop explicitly approves each new pairing. Pairing does not grant blanket permission to export keys or credentials.
- Listener closes after pairing unless user enables a temporary session.

### Remote/VPN
Remote pairing is optional and later-stage. It uses the same authenticated protocol over a user-controlled VPN or directly reachable network. No DevPortal relay is permitted; never expose an unauthenticated listener to the public internet.

## Per-task authorisation
Every task has a random task ID, protocol version, expiry, expected input/output types and human-readable summary. Require separate approval to send a private key, submit a CSR to Apple, create/overwrite a P12, return a P12, or retain/delete desktop key material. Never transfer Apple API private keys by default.

## P12 return validation
Desktop returns a 72-byte header containing P12 byte length, P12 SHA-256 digest and expected Apple certificate SHA-256 fingerprint, followed by the P12 bytes. The header and bytes are protected by the pinned TLS 1.3 session.

iPhone independently parses the P12 with the user-entered password and verifies the expected identity count, private-key/certificate match, certificate fingerprint, validity period and successful re-open after saving. Only then may it persist the P12 and show success.

## Data transfer
- Use length-delimited, bounded messages with explicit content types and maximum sizes.
- Support chunked transfer with ordering and whole-file SHA-256 verification.
- Bind every message to the authenticated session and task ID; reject expired tasks, replay, duplicate completion, unexpected types and size mismatches.
- Write incoming artifacts to protected temporary storage; commit to Keychain-backed storage only after validation.
- Never log payloads, passwords, private keys, API keys or transfer tokens.

## Key handling
- Secure Enclave keys are non-exportable and cannot be used in workflow A.
- Workflow A is available only for exportable software keys and requires explicit per-task consent.
- Prefer workflow B when the user wants the private key to remain on desktop.
- Do not transfer App Store Connect .p8 API private keys by default.
- Erase temporary buffers/files on completion, cancellation, timeout and error to the extent supported by each platform.
- P12 passwords are never persisted in metadata, manifests, logs or QR codes.

## Failure and recovery
- Dropped connections must not create partially trusted identities.
- Resume only within the same live authenticated task and after verifying the same task ID and digest.
- Cancellation/timeout discards incomplete output and temporary task keys.
- If P12 validation fails, iPhone must not import it and must report a specific error.
- If desktop finishes after disconnect, retain output only in an explicitly selected short-lived task inbox; otherwise delete it.

## Threat model
The protocol aims to reduce exposure to passive LAN observers, wrong-device pairing, replay, tampering, unsolicited file delivery and unintended key export. It does not protect against compromised endpoints, malware running as the user, mistaken authentication-string approval or physical compromise of an unlocked device. Require security review and automated tests before release. Prefer platform TLS 1.3 and established cryptographic APIs over custom cryptographic protocols.