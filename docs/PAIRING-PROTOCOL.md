# iPhone ↔ Desktop Pairing and P12 Handoff

## Status
Status: the first desktop-created P12 return path is implemented in code and its Linux/Windows, iOS Simulator and handoff-enforcement CI passed on 2026-11-29. It uses manual peer-detail entry rather than QR. Physical iPhone validation remains pending. iPhone-originated key export and remote/VPN pairing remain future work.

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
1. User creates a P-256 key and CSR in the desktop app and explicitly requests a supported Apple certificate.
2. Desktop submits the CSR using its selected Apple API connection, then verifies the issued certificate matches the saved private key.
3. Desktop creates a password-protected P12 and strictly re-imports it to verify the key and leaf certificate DER.
4. User explicitly starts the one-shot local TLS 1.3 handoff listener.
5. iPhone manually enters the desktop address, ephemeral port, one-time token and TLS certificate fingerprint, then connects directly.
6. Desktop sends the P12 only after token authentication. iPhone verifies the transfer digest, expected Apple certificate fingerprint and P-256 key/certificate match, then saves the original P12 in device-only Keychain.

Desktop retains its key copy only if the user explicitly chooses to keep it. Temporary task material is deleted after successful return by default.

## Physical-device validation checklist
Prerequisites:
- A registered iPhone UDID included in the Ad Hoc provisioning profile used by the repository's manual `iOS Ad Hoc IPA` workflow.
- The workflow's existing signing secrets configured in GitHub, and access to download its short-lived IPA artifact.
- A Linux or Windows desktop running the current DevPortal build, plus an App Store Connect API key with permissions to issue the selected development certificate. Do not send API keys, P12 passwords, one-time tokens or signing material in chat.

Positive-path run:
1. Dispatch `.github/workflows/ios-adhoc-ipa.yml` from GitHub Actions. Install the resulting `DevPortal-AdHoc-IPA` artifact on the registered iPhone.
2. Connect the iPhone and desktop to the same private Wi-Fi/LAN. Launch both apps and allow DevPortal's Local Network permission on iPhone.
3. In desktop DevPortal, import the Apple API key, generate a P-256 key/CSR, request an iOS Development certificate, and wait for the app to confirm the certificate matches the saved key.
4. Enter and confirm a P12 password (at least 12 characters). Choose **Send P12 directly to iPhone** and confirm starting the one-shot listener.
5. On iPhone, open **Receive P12 from Desktop**. Copy the host, port, token and TLS SHA-256 fingerprint from desktop. Compare the TLS fingerprint character-for-character before connecting. Enter the P12 password on the phone.
6. Record whether transfer succeeds, whether iPhone displays the saved identity and matching certificate fingerprint, and whether the desktop listener expires after the one connection. Do not capture screenshots that expose the one-time token or P12 password.

Pass criteria: TLS fingerprint pinning succeeds; the one-time token authorizes the connection; payload digest, expected Apple certificate fingerprint and P-256 key/certificate match pass; iPhone reports the identity saved to device-only Keychain; and the desktop listener cannot accept a second transfer.

Failure-path checks (start a fresh desktop listener for each):
- Enter a wrong TLS fingerprint: connection must fail and no identity may be saved.
- Enter a wrong one-time token: desktop must reject the transfer and no identity may be saved.
- Enter a wrong P12 password: iPhone must reject the identity and no identity may be saved.
- Let the listener expire without connecting: the listener must close and no identity may be saved.

Report only pass/fail, iPhone model/iOS version, desktop OS, and sanitized error text. Redact host details, tokens, fingerprints and credentials.

## Pairing and transport
### Local network
- Desktop listener is off by default and started only by explicit user action.
- Desktop creates an ephemeral self-signed TLS identity and displays its SHA-256 fingerprint, local IPv4 candidates, ephemeral port, 32-character random one-time token and expiry. No credentials or signing material appear in these details.
- iPhone connects directly using TLS 1.3 and pins the exact certificate fingerprint entered by the user.
- iPhone presents the one-time token inside the encrypted session. Desktop accepts one connection and sends the P12 only after token validation.
- Listener expires after three minutes or one transfer.
- This first version requires manual entry of the connection details. QR code and short authentication string are future UX improvements.

### Remote/VPN
Remote pairing is a planned packaged DevPortal Private Network, specified in docs/PRIVATE-NETWORK.md. The intended transport is a bundled WireGuard-compatible peer-to-peer overlay, with an iOS Network Extension client and Linux/Windows desktop endpoint. It routes only the DevPortal service address; it is not a full-tunnel internet VPN. No DevPortal relay, STUN or rendezvous service is permitted. Remote reachability requires public IPv4, global IPv6 or user-approved router port mapping; CGNAT or blocked inbound UDP can prevent relay-free connections. The existing P12 task protocol and iPhone validation remain mandatory inside the VPN. This is design only; no VPN implementation is currently present.

## Per-task authorisation
Every task has a random task ID, protocol version, expiry, expected input/output types and human-readable summary. Require separate approval to send a private key, submit a CSR to Apple, create/overwrite a P12, return a P12, or retain/delete desktop key material. Never transfer Apple API private keys by default.

## P12 return validation
Desktop returns a 72-byte header containing P12 byte length, P12 SHA-256 digest and expected Apple certificate SHA-256 fingerprint, followed by the P12 bytes. The header and bytes are protected by the pinned TLS 1.3 session. The current transfer is limited to 1 MiB and one connection.

iPhone independently parses the P12 with the user-entered password and verifies a P-256 private-key/certificate match and the expected certificate fingerprint. It saves the original P12 to device-only Keychain only after all checks pass. The P12 password is never sent to the desktop.

## Data transfer
- Use length-delimited, bounded messages with explicit content types and maximum sizes.
- Current v1 sends a bounded 72-byte header and a single P12 payload over the authenticated TLS stream; chunk-resume and multi-message task framing are future work.
- The one-time token is accepted once; reject mismatched tokens and payloads over the maximum size.
- Keep incoming P12 in memory until validation; commit to Keychain-backed storage only after validation.
- Never log payloads, passwords, private keys, API keys or transfer tokens.

## Key handling
- Secure Enclave keys are non-exportable and cannot be used in workflow A.
- Workflow A is available only for exportable software keys and requires explicit per-task consent.
- Prefer workflow B when the user wants the private key to remain on desktop.
- Do not transfer App Store Connect .p8 API private keys by default.
- Erase temporary buffers/files on completion, cancellation, timeout and error to the extent supported by each platform.
- P12 passwords are never transferred, persisted in metadata, manifests or logs.

## Failure and recovery
- Dropped connections must not create partially trusted identities.
- Resume only within the same live authenticated task and after verifying the same task ID and digest.
- Cancellation/timeout discards incomplete output and temporary task keys.
- If P12 validation fails, iPhone must not import it and must report a specific error.
- If desktop finishes after disconnect, retain output only in an explicitly selected short-lived task inbox; otherwise delete it.

## Threat model
The protocol aims to reduce exposure to passive LAN observers, wrong-device pairing, replay, tampering, unsolicited file delivery and unintended key export. It does not protect against compromised endpoints, malware running as the user, mistaken authentication-string approval or physical compromise of an unlocked device. Require security review and automated tests before release. Prefer platform TLS 1.3 and established cryptographic APIs over custom cryptographic protocols.