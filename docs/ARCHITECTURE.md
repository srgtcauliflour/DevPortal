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

The desktop shell is Tauri 2 with a Rust domain/service layer and local static frontend. Native account and key-generation commands now:
- Open the platform-native .p8 file picker inside a Rust blocking task.
- Validate imported PKCS#8 P-256 material in Rust, then write it to the native OS credential vault.
- Keep only label, Issuer ID, Key ID and opaque connection ID in a local app-data metadata file.
- Expose account summaries and inventory through narrow Tauri commands. No API private key is passed to or returned from the webview.
- Fetch devices, certificates, Bundle IDs and profiles through the fixed-origin, HTTPS-only, read-only Apple API client.
- Generate exportable P-256 software keys and PKCS#10 CSRs in Rust. Private key PEM and exact CSR are written to separate native credential-vault namespaces; only CSR PEM and an opaque key ID are returned to the UI.
- Build password-protected PKCS#12 identities from the stored PKCS#8 P-256 private key and verified Apple-issued certificate inside Rust. Use AES-256 PBE / HMAC-SHA256 defaults, strictly re-import the output and compare exact key and leaf-certificate DER before permitting native-file export. The P12 bytes never enter the webview. The password is entered in the desktop UI, passed over Tauri IPC to Rust, held in a zeroizing buffer and never persisted or logged.
- On explicit user confirmation, submit the stored CSR to Apple POST `/v1/certificates` for iOS Development or iOS Distribution. Parse the returned X.509 certificate, require id-ecPublicKey / prime256v1, and compare its uncompressed public point to the stored private key derived public point before persisting certificate DER in the OS vault.

The frontend has no filesystem or shell permissions. Tauri capabilities remain limited to core defaults; sensitive operations remain in Rust. See docs/decisions/0001-tauri-desktop-shell.md.

## Cross-device transfer
Pairing is optional and direct. The first implementation uses a one-shot TLS 1.3 listener, an ephemeral self-signed desktop certificate pinned by SHA-256, a 32-character one-time token, a three-minute expiry and a 1 MiB P12 bound. The iPhone verifies the transfer digest, expected Apple certificate fingerprint, password-protected P12 and P-256 key/certificate match before storing the original P12 in device-only Keychain. Peer details are entered manually; QR and iPhone-originated key export are future work. No relay or cloud account. See docs/PAIRING-PROTOCOL.md.

## Build and distribution
iPhone Actions currently builds Simulator only, not a signed IPA. Desktop Actions builds Linux and Windows executables; installer packaging is a later milestone.


## Packaged private remote network

The planned remote-access capability is a bundled peer-to-peer WireGuard-compatible overlay, not a hosted VPN. The preferred protocol-engine candidate is the BSD-3-Clause BoringTun Rust library, pinned to a published release after validating desktop peer/server-role support. The iPhone integration must be an embedded Network Extension Packet Tunnel Provider with the Apple `packet-tunnel-provider` entitlement; the desktop needs a TUN adapter on Linux and a bundled signed virtual adapter/driver on Windows. The UI must never run elevated; narrowly scoped services/helpers perform privileged tunnel setup with explicit consent.

The overlay uses a dedicated private subnet and only routes the DevPortal service address. No default route, LAN forwarding or internet gateway. The remote service binds only to the overlay address. VPN peer authentication does not replace application-level P12 task authorization, digest/fingerprint checks or iPhone-side P12 import validation. Each iPhone has its own revocable peer key.

Direct remote access requires an inbound-reachable desktop endpoint (public IPv4, global IPv6 or user-approved router port mapping). CGNAT, double NAT and blocked inbound UDP may make relay-free access impossible. No hidden relay, STUN, rendezvous or hosted discovery service is permitted. See docs/PRIVATE-NETWORK.md.
