# DevPortal Private Network

## Status

Architecture proposal accepted for implementation planning on 2026-11-29. A BoringTun 0.7.1 development-only harness passed a 193.83-second Linux kernel WireGuard interoperability run. This is protocol-engine evidence only: the design remains unimplemented, with no VPN tunnel, desktop service, router configuration, or iOS Network Extension.

## Product requirement

DevPortal will package a private, peer-to-peer VPN/overlay capability into its own iPhone, Linux and Windows applications. The desktop is the user's endpoint and private service host; the iPhone is an authenticated remote peer. No separate VPN app, user-installed VPN client, hosted DevPortal service, relay, identity provider, telemetry service or paid VPN provider is required.

The VPN is optional. Existing local-network TLS handoff continues to work without enabling it. VPN access is limited to DevPortal's private service network; it must not become a general-purpose internet gateway or silently route all iPhone traffic.

## Candidate protocol and implementation

Prefer the established WireGuard protocol rather than inventing a new VPN cryptographic protocol. Evaluate the BSD-3-Clause BoringTun Rust implementation as the shared protocol-engine candidate. Its published library supports iOS and Windows targets and provides the WireGuard protocol engine separately from platform tunnel/network adapters. Pin a released crate version, not an unpinned Git branch; the upstream project has warned that its master branch is undergoing restructuring. Before adoption, prove that the selected release supports the required peer/server role and can be safely integrated on all three platforms. If its API cannot support the desktop endpoint cleanly, use a maintained, compatible implementation with reviewed licensing rather than writing custom cryptography.

BoringTun reference: https://github.com/cloudflare/boringtun
Published crate: https://crates.io/crates/boringtun

## Network topology

- Assign a dedicated private overlay subnet, for example `10.77.0.0/24`; reserve `10.77.0.1` for the desktop and a unique /32 address for each paired iPhone.
- Configure the iPhone to route only the DevPortal host/service address through the tunnel. Do not install a default route (0.0.0.0/0 or ::/0).
- Bind the remote DevPortal task/P12 service only to the desktop's overlay address, not all public interfaces.
- Disable IP forwarding between the overlay and the desktop's LAN/WAN by default. The desktop endpoint only needs to receive traffic addressed to its own DevPortal service.
- Preserve the existing application-layer task authorization and P12 validation inside the VPN. VPN membership alone never authorizes a P12 download or private-key operation.
- Local LAN pairing remains available as a separate direct mode and does not require the VPN.

## Platform integration

### iPhone

- Add an embedded Packet Tunnel Provider app extension using Apple's NetworkExtension framework and `NEPacketTunnelProvider`.
- Use the platform tunnel packet-flow interface to pass packets to/from the selected WireGuard protocol engine.
- Add the required Network Extension entitlement (`packet-tunnel-provider`) to the App ID, provisioning profile and signed app/extension.
- The app must request the system's VPN configuration/connection approval and explain the private route scope. Store the peer private key in device-only Keychain; never put it in app group defaults, logs, QR text or desktop storage.
- Package the extension inside the DevPortal app. It is not a separate VPN app, but iOS still controls tunnel activation and system approval.
- Test extension lifecycle, reconnect, sleep/wake, cellular/Wi-Fi handover, DNS isolation and iOS 27 physical-device behavior. Simulator build success is not VPN validation.

Apple references:
- https://developer.apple.com/documentation/NetworkExtension/NEPacketTunnelProvider
- https://developer.apple.com/documentation/technotes/tn3134-network-extension-provider-deployment

### Linux

- Package the DevPortal endpoint service and protocol engine with the Linux desktop distribution.
- Use a TUN interface and the minimum required network-administration capability. Do not run the entire Tauri UI as root. Prefer a narrowly scoped privileged helper/service installed and authorized by the user, with a small authenticated IPC surface.
- Support systemd user/system service modes as appropriate; the user must explicitly choose whether the endpoint starts at login/boot. Explain that a sleeping, powered-off or logged-out host may not be reachable depending on service mode.
- Fail closed if TUN permissions or interface setup cannot be secured. Do not silently fall back to a public listener.

### Windows

- Package the endpoint service and a compatible signed virtual-network adapter/driver within the DevPortal installer. No separate VPN product should be required.
- Driver/service installation and firewall configuration require explicit elevation/consent. The normal desktop UI must not run as Administrator.
- Use a narrowly scoped Windows service and authenticated IPC; restrict inbound UDP to the configured VPN port and overlay service traffic.
- Support start-at-login/start-at-boot only when the user enables it. Driver signing, Windows security policy and Windows on ARM support need explicit CI/device validation.

## Remote reachability without a relay

A peer-to-peer VPN does not remove the need for an internet-reachable desktop endpoint. At least one of these must be true:

1. The desktop has a publicly reachable IPv4 address and the selected UDP port is permitted by its firewall.
2. The desktop has globally reachable IPv6 and the firewall permits the selected UDP port.
3. The user's router supports an explicit, user-approved port mapping (for example UPnP IGD or PCP), and the ISP does not block inbound traffic.

If the router is behind carrier-grade NAT, double NAT, restrictive campus/work firewall or an ISP that blocks inbound UDP, direct remote access may be impossible. Without a relay/rendezvous service, DevPortal cannot promise to connect through those networks. Do not add hidden STUN, DNS, push notification, relay or public rendezvous dependencies. The user can enter a static public IP or a hostname they control; optional DDNS is user-managed and not a DevPortal dependency. IPv6 should be supported where available.

The desktop must show a reachability diagnostic and explain exactly which condition is missing. Never expose a raw P12 endpoint to the public internet as a workaround.

## Pairing and identity lifecycle

- Generate a unique WireGuard keypair for each device peer; keep private keys in platform-native secure storage.
- Pairing is initiated by a user physically present at the desktop or through an already authenticated local session.
- Exchange only the iPhone public key, assigned overlay address, endpoint details and a short-lived pairing challenge. Never export the desktop or iPhone private VPN key.
- Verify a short authentication string / QR payload out of band; QR contains no private key or P12.
- Desktop owner explicitly approves the peer, assigns its address and records a revocable peer ID.
- Revocation removes the peer immediately and invalidates any pending P12 tasks.
- Add per-peer allowed routes, last handshake, last seen, device label and explicit revoke action. No silent peer addition.
- Rotate pairing challenges and expire unused invitations. Do not reuse the one-shot local TLS token as a long-lived VPN credential.

## P12 service over the overlay

1. iPhone establishes the private tunnel to the paired desktop.
2. DevPortal app authenticates the paired peer and opens an application-level authenticated session to the desktop's overlay-only service.
3. User requests a specific P12 task and approves it on the desktop (or uses a previously configured, narrow policy if explicitly enabled).
4. Desktop sends the bounded P12 payload only for that task. The existing task ID, expiry, one-time authorization, SHA-256 digest and expected Apple certificate fingerprint checks remain mandatory.
5. iPhone verifies the password-protected P12, P-256 key/certificate match and expected fingerprint, then saves it in device-only Keychain.
6. Task is marked complete only after iPhone validation acknowledgement. Failed or expired transfers are discarded; no silent inbox or long-lived download URL.

## Security and privacy requirements

- Private keys and P12 data are never written to VPN config files, QR codes, logs or crash reports.
- Use separate VPN peer keys and Apple signing keys.
- Keep application-layer mutual authentication and per-task authorization even though WireGuard authenticates the network peer.
- Restrict tunnel routes to the DevPortal service address. No LAN traversal or internet egress by default.
- Rate-limit handshakes and task requests; bound transfer size and duration; reject replayed task IDs and revoked peers.
- Firewall changes are minimal, visible, reversible and removed when the feature is disabled/uninstalled.
- Service updates are signed through the normal DevPortal distribution process; no auto-download of executable updates from a hosted endpoint.
- Include third-party license notices and a reproducible dependency lockfile for the selected WireGuard implementation.
- Threat-model compromised desktop/phone, stolen peer keys, malicious LAN/WAN peers, replay, downgrade, denial of service, NAT rebinding, IPv4/IPv6 leakage and privilege escalation.

## Implementation milestones

1. Extend protocol-engine interoperability coverage beyond the passing single Linux kernel-peer configuration, including known gaps; validate Windows/iOS targets and packet-flow integration separately.
2. Implement the desktop tunnel adapter and overlay-only DevPortal service; add Linux TUN permission helper and Windows signed adapter installer.
3. Implement the iOS Packet Tunnel extension and scoped route; obtain/verify Network Extension entitlement and Ad Hoc provisioning.
4. Implement device pairing, QR/short-auth verification, per-peer lifecycle and revocation.
5. Add user-consented endpoint setup (IPv4/IPv6, manual port forward, optional supported router mapping) and reachability diagnostics.
6. Route P12 tasks over the overlay and validate on a physical iPhone over cellular with the desktop on a different internet connection.
7. Test no-relay failure cases including CGNAT, blocked UDP, sleep/offline desktop, key revocation, tunnel reconnect and network switching.

No milestone is complete until Linux, Windows and a physical iPhone are tested. A compiling VPN engine is not a working remote VPN.
