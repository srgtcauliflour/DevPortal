# DevPortal — AI Handoff and Project State

Canonical pickup document. Read before changing code. Maintained for any AI assistant or contributor continuing the project without chat history.

Last updated: 2026-11-29
Latest fully green commit: bdb97f42146a39191924eead49470788c9d56120. Desktop Core passed Linux and Windows formatting, Clippy, tests and release builds; Desktop App passed Linux and Windows builds; iOS Simulator build and handoff enforcement passed. The opt-in Linux kernel WireGuard interoperability test also passed with 193.83 seconds of traffic. This validates one Linux kernel peer configuration only; it does not validate macOS, NAT, other network stacks or the full Private Network feature. Physical-iPhone validation of the local TLS handoff remains pending.
Repository: https://github.com/srgtcauliflour/DevPortal
License: Apache-2.0

## Mission and requirements
DevPortal is an open-source, local-first Apple Developer account and signing toolkit with independent native iPhone/iPad, Linux and Windows clients. iPhone works independently wherever iOS and Apple's supported APIs permit. Linux and Windows are full-featured clients, not thin companions, and must work without an iPhone.

No DevPortal backend, relay, hosted signing service, identity provider, telemetry or mandatory cloud dependency. Apple is the only required external service. Bring your own credentials, support multiple Apple API connections and teams, and keep secrets local. No silent key sync. Never log or commit credentials, private keys, P12 bytes, passwords or profile contents.

Optional PC handoff must return the actual completed P12 bytes to the initiating iPhone. iPhone independently validates key/certificate match and expected fingerprint, then saves the P12 in device-only Keychain before success. A CSR cannot reconstruct its private key. Secure Enclave keys are non-exportable. Exportable iPhone software keys require explicit per-task consent.

User authorises direct commits, PRs, merges and workflow management. Prefer major milestones.

## iPhone status
Implemented in apps/ios/DevPortal: SwiftUI navigation; multiple App Store Connect connections; p8 import and device-only Keychain; on-device ES256 JWT and direct API requests; read-only devices/certificates/profiles/Bundle IDs; P-256 software keys and PKCS#10 CSR; Apple certificate requests and key matching; password-protected P12 import and validation; Development/Ad Hoc profile creation and secure persistence; ZIP signing package builder with expiry/device/fingerprint checks.

Not yet verified or implemented: real Apple-account validation; CMS profile parsing and complete installability validation; physical-device validation of the implemented desktop-created P12 receiver and Keychain persistence; native P12 export from an iPhone Security.framework identity; signed installable IPA. iOS CI is Simulator-only unless the manual Ad Hoc workflow is run with signing secrets.

## Desktop status
Implemented:
- Rust domain core in desktop/src/lib.rs, safe task IDs and P12 lifecycle state machine requiring iPhone validation before completion.
- desktop/src/apple_api.rs: direct read-only App Store Connect client, PKCS#8 P-256 credential validation, ES256 JWT creation, devices/certificates/profiles/Bundle IDs inventory, HTTPS-only requests, fixed Apple origin, redirects disabled, 30-second timeout, trusted pagination host/path checks, 20-page/4,000-resource limits and sanitized errors. Private PEM is zeroizing in memory.
- desktop/src/credential_vault.rs: OS-native binary credential storage via Windows Credential Manager and Linux Secret Service; fixed service namespace; validated per-connection IDs; zeroizing read buffers; fail-closed behavior without plaintext fallback.
- desktop/app/src-tauri/src/main.rs: native .p8 file picker, Rust-side key validation, credential-vault write, account metadata persistence, list/remove commands, read-only inventory, CSR generation and explicit Apple certificate issuance with returned key-match verification.
- desktop/src/signing.rs: P-256 software key generation, PKCS#10 CSR generation and X.509 certificate public-key matching. Private key is zeroizing in memory and written only to a separate OS-vault namespace; only CSR and opaque key ID reach the UI.
- desktop/src/apple_api.rs: explicit POST `/v1/certificates` for IOS_DEVELOPMENT and IOS_DISTRIBUTION, sending the exact PEM CSR text and decoding bounded DER certificate content.
- desktop/app/src-tauri/src/main.rs: explicit Apple certificate issue command loads the saved CSR, API key and signing key from native vaults; verifies returned certificate is P-256 and matches the selected private key; stores only verified certificate bytes in a separate native-vault namespace keyed by signing-key ID, certificate type and Apple certificate ID so repeated issuance does not overwrite an earlier local certificate.
- Account metadata uses same-directory temporary files and atomic persist/replace, with a regression test for repeated saves.
- desktop/app/ui/index.html: multiple labelled account connections, secure import UI and read-only inventory view.
- Account metadata is non-secret local app-data JSON; private API key bytes never enter the webview. File picker runs in a blocking task, import size is bounded at 64 KiB, max 50 accounts.
- Tauri capability remains core:default only; no frontend filesystem, shell or broad network permissions.
- Commit f29b592 passed all four workflows. The certificate milestone then exposed rustfmt changes, an incorrect X.509 PublicKey import path and an unused import. Commit d78c1a3 fixed formatting but its handoff guard failed because the canonical file was not changed in that push. The follow-up handoff update also did not modify the file due to a stale text replacement. Commit f9cf3ef fixes the X.509 imports; this commit now updates the canonical handoff explicitly. Fresh CI for f9cf3ef and this handoff correction must pass before the certificate milestone is called green.

Not yet verified:
- Live Apple-account inventory using a user's real API key and suitable role.
- Interactive Secret Service on a logged-in Linux D-Bus desktop and Credential Manager in a real Windows user session.
- Desktop P-256 key/CSR and Apple certificate request/key-match implementation is present but awaits CI and live Apple-account validation. P12 import/export, CMS profile parsing and signing packages remain unimplemented.
- QR/TLS pairing and artifact transfer; installer packaging/signing.
- Full desktop/iPhone feature parity. Do not imply Apple API or native-vault live validation from compilation/unit tests.

## Security implementation notes
- Never derive Debug for credential structures or log key bytes, JWTs or API response bodies.
- Desktop UI sends only account label, Issuer ID and Key ID; the .p8 path and bytes are handled by a native picker/Rust command.
- OS vault errors fail closed. No plaintext fallback.
- The desktop API client uses fixed Apple origin, HTTPS only, redirects disabled, bounded pagination and generic errors.
- Local metadata contains only opaque ID, label, Issuer ID and Key ID. Removing an account deletes the vault entry and metadata.
- API keys are scoped to the account/team context selected by the user. The label is user-defined; Apple API key permissions govern access.

## Pairing specification
docs/PAIRING-PROTOCOL.md specifies the direct handoff. Desktop-created P12 transfer is implemented in code: a user-started, one-shot TLS 1.3 listener bound to a private IPv4 interface, manual peer details, pinned ephemeral certificate, one-time token and bounded payload. The iPhone receiver validates digest, certificate fingerprint and key/certificate match before device-only Keychain persistence. CI and physical-device validation remain pending; QR pairing and iPhone-originated key export are not implemented.

## Architecture decision
Tauri 2 selected for the desktop shell. Rust remains the domain/service layer. Frontend assets are local. Sensitive operations belong in Rust/native services, never browser storage. See docs/decisions/0001-tauri-desktop-shell.md.

## Repository map
- apps/ios: native SwiftUI app.
- desktop/src/lib.rs: Rust domain core and module exports.
- desktop/src/apple_api.rs: Apple JWT and read-only inventory client.
- desktop/src/credential_vault.rs: native OS secure credential store adapter.
- desktop/app/src-tauri/src/main.rs: Tauri commands, native file picker and local account metadata.
- desktop/app/ui/index.html: local desktop account/inventory UI.
- .github/workflows/ios-build.yml: Simulator build, not IPA.
- .github/workflows/desktop-core.yml: Linux/Windows Rust core checks.
- .github/workflows/desktop-app.yml: Linux/Windows desktop executable build.
- .github/workflows/handoff-required.yml: requires HANDOFF.md update in every push/PR.
- docs/ARCHITECTURE.md, docs/PAIRING-PROTOCOL.md, docs/ROADMAP.md, docs/APPLE-API.md.
- docs/decisions/0001-tauri-desktop-shell.md: framework decision.

## Next milestones
1. Validate the direct P12 handoff on a physical iPhone and confirm device-only Keychain persistence; Simulator CI only proves the app builds.
2. Validate App Store Connect inventory/certificate issuance against a real Apple account and exercise Secret Service / Credential Manager in interactive Linux and Windows sessions.
3. Implement CMS provisioning-profile parsing and installability checks, then complete signing-package validation.
4. Continue M6.5 only after the protocol-engine evidence review: exercise longer sessions and the known gaps (macOS ARM, NAT, TCP/smoltcp, cookie load and REJECT_AFTER_TIME), then validate platform tunnel integration independently.
5. Add release packaging/signing, SBOM, threat-model review and accessibility work.

## Mandatory update protocol
Every implementation, bug fix, refactor, dependency, workflow, UI, architecture or documentation change must update HANDOFF.md in the same commit/PR. Update date, verified state, file map, CI evidence, limitations and next steps. Update README/ROADMAP when public status changes. CI enforces this.

Never mark a placeholder complete. Distinguish implemented, tested, Apple-account validated and physical-device validated. Simulator build is not an IPA. Desktop compilation is not an installer. Commit f29b592 passed all four workflows. Commit 2415c47 introduced Apple certificate request and matching but failed Rust formatting. Commit aa5d170 preserved certificates by Apple certificate ID and fixed the certificate selector. Commit d78c1a3 applied rustfmt, but handoff enforcement failed because HANDOFF.md was not included in that push. Commit e0630f5 repeated that guard failure because the attempted text replacement left the file unchanged. Commit f9cf3ef fixed the X.509 PublicKey import path and removed an unused import; CI found one rustfmt import-wrap difference, corrected in 62bb871. Review also found the CSR test fixture used literal backslash-n characters rather than PEM newlines. This commit corrects the fixture so the PEM validation test exercises a real CSR-shaped value. Handoff enforcement passed on c74fdef; current CI is pending.

## Latest continuation update — 2026-11-29
- Commit `701d3598` corrected the CSR PEM test fixture. Its iOS build and handoff guard passed. Desktop Core formatting, Clippy, tests and release builds passed on Linux and Windows; Linux Tauri build passed; Windows Tauri build was still running at the last poll.
- Commit `b55d9eb0` changed certificate retrieval to explicitly GET `/v1/certificates/{id}` with the documented `fields[certificates]` selector for `certificateContent`, instead of assuming the POST response includes certificate DER. Its handoff guard failed because the prior scripted edit did not actually change this file; this update fixes that omission. The new certificate readback change still requires fresh CI.
- Apple’s current App Store Connect API documentation lists `certificateContent` as a selectable certificate field on the GET collection and individual-resource endpoints. Do not claim live-account validation yet.
- Next: pass all CI for the explicit certificate readback change, validate against a real Apple account, then implement password-protected P12 creation with a pure-Rust PKCS#12 writer and round-trip validation before adding the native save and iPhone pairing transfer paths.

## CI correction — 2026-11-29
- Commit `b55d9eb0` changed the Apple certificate flow to POST for certificate creation, then GET the created resource with the documented certificateContent field selector. Its Linux Desktop Core Clippy run exposed that the helper function was not included in the committed source blob, although its test and call site were present.
- This commit adds the missing `certificate_read_url` helper to the actual source file. The earlier working tree blob was not part of the commit tree; this correction makes the implementation complete. Fresh CI is required.

## Certificate readback compile correction — 2026-11-29
- Commit `224126f0` added the missing `certificate_read_url` helper and passed formatting. Linux Clippy then caught that the POST request consumed the JWT String before the follow-up GET reused it.
- This commit borrows the JWT for the POST request so the same short-lived token can authorize the certificate readback GET. No token is logged or exposed to the UI. Fresh Linux/Windows CI is required.

## JWT ownership correction — 2026-11-29
- Commit `1760cb34` added the certificate readback helper. Linux Clippy found the POST request still moved the JWT String, despite the GET request borrowing it. This commit changes both POST and GET request builders to borrow the same short-lived token. CI must be rerun.


## P12 generation milestone — 2026-11-29
- Fixed the certificate readback URL regression found by the latest Desktop Core test run: the base URL no longer ends with an empty path segment before appending Apple's certificate ID.
- Added the pure-Rust `p12-keystore` PKCS#12 writer and strict re-import validation to the shared desktop Rust signing core. The generated identity contains the existing PKCS#8 P-256 key and matching Apple X.509 certificate, uses AES-256 PBE / HMAC-SHA256 defaults, and is rejected unless strict re-import yields the same key DER and leaf certificate DER.
- Added password validation (12–256 bytes, NUL rejected), SHA-256-derived local key identifier, key/certificate mismatch rejection, wrong-password and round-trip tests.
- This core milestone still needs fresh Linux/Windows CI and Apple-platform interoperability testing. Desktop native save and direct QR/TLS pairing / return of actual P12 bytes to the initiating iPhone are the next implementation steps.
- Security note: the PKCS#12 library internally owns key material during encoding/import; surrounding key DER and output buffers are zeroizing, but no claim is made that every internal crate allocation is securely erased.


## Native desktop P12 export milestone — 2026-11-29
- Added a Tauri command that locates the verified certificate using signing-key ID, Apple certificate ID and certificate type; combines it with the private key inside Rust; creates and strictly re-imports the password-protected P12; then writes it using a native save dialog and same-directory temporary file.
- The password is moved into a zeroizing buffer and is never persisted. P12 bytes remain inside Rust and are never returned to the webview. The UI reports only filename, byte length and verification status.
- Added password/confirmation UI and explicit confirmation before export. Generating a new CSR clears previously selected certificate state.
- Desktop P12 generation + native local-file export is implemented in code, but awaits fresh CI and Apple/macOS/iOS interoperability validation. Direct P12 return to iPhone remains unimplemented.

- Documentation follow-up: README, ROADMAP, ARCHITECTURE and desktop README now describe the new desktop P12 generation/export milestone and its pending CI/interoperability status.

- CI correction: rustfmt caught formatting-only differences in the new P12 core; this commit aligns the shared Rust signing module with the CI formatter. The previous P12-core commit's formatting job was red; the latest run must be green before calling it validated.

- Follow-up CI correction: rustfmt required import grouping and two additional line wraps in `desktop/src/signing.rs`; those formatting differences are corrected in this commit.

- Follow-up CI correction: the formatter orders the `sha2` import after `rcgen`; corrected the final import-order difference in the P12 signing module.


## Direct P12 handoff transport — 2026-11-29
- Added a one-shot desktop receiver in `desktop/src/pairing.rs`: binds only to the local LAN interfaces on an ephemeral port, creates an ephemeral self-signed TLS identity, and exposes its SHA-256 certificate fingerprint for manual pin verification on the iPhone.
- The receiver accepts one TLS 1.3 connection for at most three minutes, requires a random 32-character one-time token, then sends a bounded P12 with a 72-byte header containing byte length, P12 SHA-256 and expected Apple certificate SHA-256. P12 bytes remain in memory; no relay or disk inbox is used.
- Added constant-time token comparison and fingerprint tests. The receiver is not yet wired to the desktop UI or iPhone Network.framework client; this is the transport core only and requires Linux/Windows CI plus end-to-end device testing.
- Pairing v1 uses manual entry of host, port, one-time token and TLS fingerprint rather than QR scanning. QR provisioning can be added after the authenticated transport is validated.

- Transport lifetime correction: the expected Apple certificate fingerprint is copied into a fixed-size digest before the asynchronous one-shot server task is spawned, so the task owns all data and does not retain a borrowed certificate slice.

- Wired the desktop Tauri UI to the one-shot handoff core. After explicit confirmation, the native command recreates and strictly validates the P12, starts the TLS 1.3 listener and returns only host candidates, port, one-time token, TLS fingerprint and expected Apple certificate fingerprint. The P12 bytes stay inside the Rust task and are sent directly to the connected phone. The UI never receives the P12.
- Desktop listener is limited to one connection, a three-minute expiry and a one-time token. iPhone client and end-to-end testing are still pending.


## iPhone direct P12 receiver — 2026-11-29
- Added an iOS Network.framework receiver that requires TLS 1.3 and pins the desktop's ephemeral TLS certificate by SHA-256 fingerprint supplied out-of-band.
- The iPhone sends the 32-character one-time token, reads the bounded transfer header and P12 bytes, verifies the P12 SHA-256 digest, then imports via Security.framework. It independently verifies the P12's P-256 key/certificate match and compares the Apple certificate fingerprint from the authenticated transfer header before storing the original P12 in device-only Keychain.
- Added a Receive P12 screen with manual host/port/token/TLS-fingerprint entry and the existing P12 password prompt. The P12 password is not transferred to desktop and is cleared after the attempt. Added the iOS local-network usage description.
- This first pairing UX is manual rather than QR-based. Simulator CI validates compilation only; local-network permission, pinned TLS handshake and actual iPhone Keychain persistence still require physical-device testing.

- CI correction: applied rustfmt's required module ordering, import grouping and line wrapping to the new TLS pairing core.

- iOS project-generation correction: the local-network Info.plist setting was initially inserted as a literal escaped newline in project.yml. Replaced it with a real YAML line break so XcodeGen can parse the project.

- iOS receiver navigation correction: added the new Receive P12 screen to the main workspace list; tightened one-time-token validation to explicit ASCII hexadecimal checks and made the NWConnection ready-state continuation one-shot.

- iOS CI correction: the Network.framework client now annotates checked-continuation return types explicitly, uses the modern SecTrustCopyCertificateChain API, and the receive form uses explicit SwiftUI Section header builders for compatibility with the project's Xcode toolchain.

- Documentation follow-up: README, ROADMAP, ARCHITECTURE and PAIRING-PROTOCOL now describe the direct TLS 1.3 desktop-to-iPhone P12 transfer and its manual pinning UX; QR and iPhone-originated key export remain future work.
- Password handling clarification: the desktop P12 password is typed into the desktop UI and crosses Tauri IPC to the native Rust command. It is not persisted or logged and is held in a zeroizing Rust buffer. P12 bytes never enter the webview.

- Documentation accuracy pass: corrected the README, roadmap, architecture and pairing protocol to distinguish the implemented desktop-created P12 transfer from future QR pairing and iPhone-originated key export. Updated security wording to clarify the desktop password crosses Tauri IPC but is not stored/logged, while P12 bytes remain native Rust and transfer directly to the phone.

- Tauri command registration correction: explicitly registered both native P12 commands in the invoke handler. This ensures the desktop UI can invoke local P12 save and direct iPhone handoff; previously the functions existed but were not exposed through Tauri's command router.

- README wording correction: the desktop P12 password is entered in the web UI and passed over Tauri IPC, so documentation now states accurately that only the P12 bytes are kept out of the webview.

- Network exposure hardening: the one-shot handoff listener now binds to a selected RFC1918 private IPv4 interface only, rather than 0.0.0.0. It no longer listens on public or unrelated interfaces.

- Desktop UI script correction: removed literal escaped newline tokens between P12 event handlers and ensured the P12 password fields are cleared in the native export handler's finally path, including failures.

- Physical-device test path: switched normal iOS Simulator CI to GitHub's Xcode 27 runner and added a manual Ad Hoc IPA workflow. It requires four repository Actions secrets (base64 Distribution P12, P12 password, base64 Ad Hoc profile and Team ID), validates the profile app identifier/device list, creates a temporary CI keychain, exports a signed IPA artifact and cleans up signing assets. See docs/IOS-TESTING.md. Workflow has not yet been run because the repository secrets are not readable from this session.

- Ad Hoc IPA workflow hardening: use macOS-native base64 decoding and persist cleanup paths to GITHUB_ENV immediately after creating the temporary keychain/profile, ensuring the always-run cleanup can remove them even if a later signing step fails.

- Ad Hoc profile decoding correction: switched the provisioning-profile base64 decode command to macOS BSD base64's `-D` option, matching the P12 decode path.


## Packaged Private Network requirement — 2026-11-29

User requirement: add remote P12 retrieval while the iPhone is away from the local network. Linux/Windows DevPortal will host a built-in private VPN endpoint; the iPhone DevPortal app will contain the VPN client. It must be a packaged product feature, not a requirement to install a separate VPN application or depend on a hosted VPN/relay provider.

Architecture documented in `docs/PRIVATE-NETWORK.md`:
- Preferred protocol is established WireGuard, with Cloudflare BoringTun (BSD-3-Clause) as a candidate shared Rust protocol engine. Pin a released crate, not upstream master. Do not adopt until peer/server-role support and all target integrations are proven.
- iPhone uses an embedded Network Extension Packet Tunnel Provider and requires Apple's `packet-tunnel-provider` entitlement in App ID/provisioning. This is bundled in the DevPortal app but remains subject to Apple's entitlement and system VPN approval.
- Linux requires a TUN interface and narrowly scoped network-admin privilege; Windows requires a bundled signed virtual adapter/driver and explicit elevated installation. Never run the normal Tauri UI as root/Administrator.
- Overlay uses a dedicated private subnet, routes only the DevPortal service address, does not install a default route, and does not forward traffic to the host LAN/WAN. Bind remote P12 service only to overlay IP.
- VPN peer authentication is additional to, not a replacement for, existing app-level task authorization, one-time approval, digest/fingerprint verification and iPhone P12 validation. Each iPhone gets a separate revocable VPN peer key.
- No hosted relay, STUN, rendezvous or mandatory third-party discovery. Direct remote connectivity requires public IPv4, global IPv6 or explicit router port mapping. CGNAT, double NAT or blocked inbound UDP can make relay-free remote access impossible; report this honestly.
- Current LAN TLS P12 path remains independent and must continue working without VPN.
- The design is not implemented. Do not describe a working VPN, remote P12 transfer, router auto-configuration or Apple entitlement as complete.
- Next implementation stride: validate BoringTun release API and server/peer role in a Rust harness; prove Linux/Windows tunnel adapters and iOS packet-flow integration; then build desktop endpoint/service and iOS Network Extension extension. See `docs/PRIVATE-NETWORK.md`, `docs/ARCHITECTURE.md`, `docs/PAIRING-PROTOCOL.md` and `docs/ROADMAP.md`.


## Private Network protocol-engine spike — 2026-11-29
- Added BoringTun 0.7.1 as a pinned development-only dependency and a Rust unit-test harness that constructs two independent WireGuard peer sessions, initiates a handshake from the iPhone-side peer, authenticates/responds on the desktop-side peer and processes the response on the initiator.
- This is a protocol-engine compatibility test only. It does not add a production VPN dependency, TUN adapter, UDP listener, route, service, iOS Network Extension or remote P12 path.
- The published BoringTun crate is BSD-3-Clause and documents iOS and Windows library targets; the source exposes a per-peer `Tunn` API. Desktop TUN/UDP orchestration and server peer management remain platform adapter work. Do not treat this smoke test as security review or proof of complete platform integration.
- Fresh Desktop Core Linux/Windows CI is required. The remote Private Network design and platform constraints are in `docs/PRIVATE-NETWORK.md`.

- BoringTun smoke-test CI correction: Linux rustfmt required the two peer-constructor assignments on single lines. Corrected the formatting; rerun the Desktop Core workflow and inspect whether the handshake test itself passes on both Linux and Windows.

## Latest continuation update — 2026-11-29 (WireGuard data-plane test)
- Read the canonical handoff plus the roadmap, architecture, pairing protocol, private-network design, desktop README and Tauri desktop-shell ADR before continuing.
- Confirmed that the latest fully green commit is still `f29b59269f21fc3294b7660d123eca37416cbfae`. The latest prior main commit `fae57fb557238e4bfc1f62421e3e0a33f48887a3` contains the BoringTun 0.7.1 development-only handshake compatibility test; its current CI status was not available from the repository status endpoint at review time.
- Expanded `desktop/src/private_network.rs` from handshake-only coverage to an in-memory two-peer test that also sends encrypted IPv4/UDP packets in both directions and checks the decrypted packet bytes. This remains a protocol-engine test only; it does not add UDP sockets, timers, a TUN interface, routes, a desktop endpoint service or an iOS Network Extension.
- Corrected `desktop/README.md` to reflect the actual code: desktop P12 creation/export and the local TLS 1.3 iPhone handoff are implemented in code but await CI and physical-device validation; desktop P12 import, CMS parsing, QR pairing and packaged VPN remain unimplemented.
- Fresh CI for this update is pending. Do not mark the data-plane test or the broader private network milestone complete until Linux and Windows tests pass and the platform-specific integration is separately validated.
- Next stride: use CI feedback to correct the packet-exchange harness, then build a narrowly scoped UDP/timer orchestration layer around the per-peer BoringTun API. Do not add privileged TUN setup or platform adapters until the packet loop, timer handling, peer lifecycle, allowed-IP enforcement and bounded error behavior are designed and tested.


## Latest continuation update — 2026-11-29 (CI inspection and packet fixture hardening)
- Checked the GitHub commit status endpoint for `365e5195f3d5b8a6e3f2ec08535c4522279d843d`: it returned no status records. The GitHub connector's commit-workflow lookup explicitly returns only pull-request-triggered runs and returned no runs for the latest push commits. Therefore CI status for the recent direct pushes is unknown from the available Actions interface; do not label them failed or green. The repository Actions page is available at https://github.com/srgtcauliflour/DevPortal/actions.
- Inspected `.github/workflows/desktop-core.yml`: pushes changing `desktop/**` trigger the Linux and Windows matrix with rustfmt, Clippy (`-D warnings`), workspace tests and release builds. This is the workflow that must validate the latest protocol-engine test.
- Hardened `desktop/src/private_network.rs`: fixed packet-length construction to avoid overlapping mutable/immutable borrows; replaced the zero-payload UDP fixture with a 4-byte application payload, correct UDP length, and a computed IPv4 header checksum. The test still exercises in-memory BoringTun peers only and does not imply a live tunnel.
- Latest code commit: `54198ff27527e28fdfa9d13bdc96e7008bd05bbe`. Fresh CI remains unverified through the available workflow-run interface. If the user can view Actions, ask them to share a failing job/log only if the repository run cannot be accessed through an Actions read endpoint.
- Next engineering step after CI feedback: add a pure Rust packet-loop/UDP transport harness with bounded queues, peer state and timer-driven `Tunn::update_timers`/egress handling, keeping OS TUN and route changes out of this stride.


## Dependency risk — BoringTun 0.7.1 sustained-session regression
- During continuation research, found open upstream issue cloudflare/boringtun#495 reporting that 0.7.1 library-only `Tunn` sessions can stop receiving transport packets roughly 15–30 seconds after handshake, while handshakes continue to succeed; the issue reporter states 0.6.0 did not show the symptom in their environment.
- This is an upstream report, not independently reproduced in DevPortal. The current in-memory handshake/packet test is too short and uses two BoringTun peers, so it does not rule out interoperability or sustained-session regressions against another WireGuard implementation.
- Do not build production transport around 0.7.1 or silently downgrade to 0.6.0. First add a sustained-session interoperability test against an independent WireGuard peer, exercise timer updates and keepalive/rekey windows, and review upstream fixes/releases. Keep the crate pinned until a version decision is evidence-based.
- Source: https://github.com/cloudflare/boringtun/issues/495 ; version API docs: https://docs.rs/boringtun/0.7.1/boringtun/noise/struct.Tunn.html


## Latest continuation update — 2026-11-29 (Clippy correction)
- Inspected Desktop Core CI for commit `54198ff27527e28fdfa9d13bdc96e7008bd05bbe`: both Ubuntu and Windows passed rustfmt but failed Clippy on `chunks_exact(2)` in the IPv4 checksum fixture (`clippy::chunks_exact_to_as_chunks`, Rust 1.100). Tests and release builds were skipped in both jobs because Clippy failed.
- Updated the checksum fold to use `as_chunks::<2>().0.iter()`, preserving the existing behavior of summing complete 16-bit words and ignoring any trailing byte. This is a lint correction; it does not address the sustained-session interoperability risk described above.
- The current code has not yet been validated by a fresh Desktop Core run. Review the new Linux and Windows CI results before proceeding.
- Next stride remains an independent WireGuard peer sustained-session interoperability test covering timer updates and keepalive/rekey windows. Do not build production transport around BoringTun 0.7.1 until the reported regression is ruled out or resolved.


## Latest continuation update — 2026-11-29 (Rustfmt follow-up)
- Commit `abe460720174bc2561362983779dbb713ac5dc3b` replaced the Clippy-rejected constant-size `chunks_exact(2)` use with `as_chunks::<2>()`, but both Linux and Windows Desktop Core jobs then failed the formatting gate. CI's exact rustfmt output split the chain across lines and collapsed the fold closure to one line.
- Applied the CI formatter's exact layout in `desktop/src/private_network.rs`. Clippy, tests and release builds were skipped in that run; the current correction still needs a fresh Desktop Core result.


## CI result — Clippy and formatter correction (2026-11-29)
- Commit `6dd9138167c38ee926e191e101a2b2cbd257648b` is green across all four workflows: Desktop Core (Linux and Windows formatting, Clippy, tests and release builds), Desktop App (Linux and Windows builds), iOS Simulator build and handoff enforcement.
- This resolves the packet fixture Clippy and rustfmt blockers. The test still exchanges packets between two in-memory BoringTun peers only; it is not independent interoperability evidence and says nothing about the reported sustained-session regression.
- Next engineering stride: add and run an independent WireGuard-peer sustained-session interoperability check covering timers and keepalive/rekey windows. Keep BoringTun pinned and do not begin production transport orchestration until the 0.7.1 risk is evaluated.


## Independent WireGuard interoperability test — 2026-11-29
- The Linux-only opt-in integration test exercises BoringTun 0.7.1 against Linux kernel WireGuard over real UDP. It configures the kernel peer through generic netlink (no `wg` CLI or key/config files), exchanges encrypted ICMP echo packets, updates BoringTun timers every 250 ms, enables 25-second keepalives and sustains traffic for 190 seconds.
- The test passed in GitHub Actions for 193.83 seconds, crossing the reported 15–30 second window and the 120-second rekey boundary. It requires `DEVPORTAL_WG_INTEROP=1` and runs separately with root privileges; ordinary Linux/Windows Desktop Core jobs skip this privileged test. Windows CI runs the platform-neutral BoringTun tests and does not claim independent WireGuard interoperability.
- The upstream report remains open. A later issue comment describes an unsuccessful Linux reproduction over 100–150 seconds and notes gaps including macOS ARM, NAT, TCP/smoltcp, cookie load and runs past `REJECT_AFTER_TIME`. This passing Linux configuration narrows the risk but cannot disprove those untested cases: https://github.com/cloudflare/boringtun/issues/495#issuecomment-7052048278
- This is interoperability evidence for one Linux kernel-peer setup, not security review or production VPN validation. It does not validate TUN adapters, routing, Windows/macOS/iOS integration, Network Extension behavior or the packaged Private Network feature.


## Interop harness CI follow-up — 2026-11-29
- Initial CI for commit `a879cc24d306ea4cc9500f5f1858418471ee1b0c` caught rustfmt differences in the new Linux integration test before Clippy or test execution. This follow-up applies the formatter output and removes unused test imports; the checksum helper uses `as_chunks::<2>()` to avoid the repository's strict Clippy lint.
- Fresh Linux and Windows Desktop Core CI is required. The 190-second Linux kernel WireGuard session has not run yet.


## Interop harness formatting correction — 2026-11-29
- Commit `6c6874e06a4692295eaa1475c9ff149415cdf619` passed source checkout but both Desktop Core formatting checks identified two more rustfmt layouts in the checksum fold and timer packet send. Clippy and runtime tests were not reached.
- Applied the exact CI formatter output. The 190-second kernel WireGuard test remains pending fresh CI.


## Kernel interop key-file correction — 2026-11-29
- The first Linux runtime attempt reached the new integration test after 23 core unit tests passed. The kernel namespace setup succeeded, but `wg set` could not open the non-root-owned key file from inside `ip netns exec` (`fopen: Permission denied`). No sustained traffic was sent.
- Changed the test to pipe its deterministic, test-only private key to `sudo tee`, set mode 0600, and remove it with `sudo rm` during cleanup. The key is not printed or committed. Fresh Linux/Windows CI is required; the interoperability result remains unknown.


## Kernel interop configuration stdin correction — 2026-11-29
- CI confirmed that `wg set` could not read a temporary key file inside the disposable network namespace, even after creating it as root with mode 0600. The integration test stopped before handshake or sustained traffic.
- Removed the key file. The harness now passes its deterministic test-only WireGuard config to `wg setconf` through stdin, so test key material is neither persisted nor printed. Fresh CI is required; the independent interop outcome is still unknown.


## Namespace key setup correction — 2026-11-29
- Commit `c920683d8c6b0cf1c1e7e3777c30797579dd1ef7` also failed at kernel setup: the `wg` binary could not open `/dev/stdin` after `ip netns exec` (`fopen: Permission denied`). No handshake or traffic was tested.
- The harness now pipes the fixed test key into a root shell running inside the namespace; that shell creates a mode-0600 transient file in its own mount namespace and immediately invokes `wg set`. The key is never included in a command argument, output or committed file. Fresh CI is required to see whether this setup works.


## Linux key-file visibility adjustment — 2026-11-29
- Commit `bcd2b20ad9d8c14bdd1717cc88934c15202efa25` still failed before handshake: `wg setconf` reported `fopen: Permission denied` for `/dev/stdin`, even though the root shell received the pipe. No independent packet traffic was exercised.
- Moved the generated deterministic key file into Cargo's ignored `target` directory and set mode 0644 so the isolated namespace can read it despite runner UID/mount mappings; the file is removed on test cleanup and never printed or committed. Fresh CI will decide whether this environment issue is resolved.


## Test-key visibility formatting correction — 2026-11-29
- Commit `b2515f49007ba954d4ebd939d674bb6f8fc60b58` was rejected by rustfmt on two lines in the Linux integration test before Clippy or runtime tests.
- Applied the exact CI formatter layout. The next Desktop Core run will exercise the updated readable test-key path.


## Namespace key path correction — 2026-11-29
- Commit `c5652cf9e89f9483d6fea1663b4fc030fc98969e` showed the namespace could not traverse the runner's `/home/runner/...` checkout path to read the key, even with mode 0644. This is consistent with the runner home-directory permissions, not a WireGuard protocol failure; no handshake ran.
- Moved the transient mode-0644 deterministic test key to `/tmp`, which is traversable from the isolated namespace. It remains test-only, is removed at test exit, and is never logged or committed. Fresh CI is needed to validate this path.


## Host-namespace WireGuard interop harness — 2026-11-29
- The `/tmp` key-file attempt in commit `79a2b7b6c2a87a44f0b36a2fc40370841118498c` still failed with `fopen: Permission denied` inside `ip netns exec`; formatting, Clippy and 23 core tests passed, but no handshake ran.
- Simplified the harness to create a uniquely named kernel WireGuard interface directly in the isolated GitHub Actions runner namespace. This removes the extra mount namespace that blocked key reads while still testing BoringTun against Linux kernel WireGuard over real UDP.
- The 190-second ping now routes through that kernel interface, and the ephemeral key is removed during cleanup. Fresh CI must confirm setup and sustained traffic before this is considered an interoperability result.


- Follow-up review caught and corrected an escaped-newline typo in the transient key writer. The host-namespace harness commit is `761c0e3dee564fd4ff25b45af4d0895b6094c944`; the corrected key-file content is included in this follow-up.


## Host-namespace harness formatting follow-up — 2026-11-29
- Commit `33cb947de3a42557c2ab9eea67b3b34e7f86fec2` corrected the test key newline; Linux and Windows Desktop Core both stopped at rustfmt, before Clippy or runtime. Applied the two reported formatter layouts. The interop run is still pending.


## WireGuard config via stdin — 2026-11-29
- The host-namespace harness in commit `940a567a7963ea90cf892e661db72dd8b637eee9` passed rustfmt and Clippy, but Linux CI still got `fopen: Permission denied` when `wg set` opened a transient `/tmp` key. No handshake ran.
- Removed the transient key file and changed kernel setup to pass the deterministic WireGuard configuration through `wg setconf` stdin in the host namespace. This keeps key material out of files and command arguments. Fresh CI will show whether stdin configuration is supported by this runner.


- Follow-up review corrected the config literal so the stdin data contains real line breaks in the WireGuard config format. No protocol result is available yet.


## Root-owned transient WireGuard key attempt — 2026-11-29
- Commit `e66f543bf5b9d71455b2ffb4900ad5aa271702d5` passed formatting and Clippy. The Linux integration test still failed before handshake because `wg setconf` could not open `/dev/stdin` (`fopen: Permission denied`).
- For one final runner diagnostic, changed setup to create a mode-0600, root-owned deterministic key under `/run` with `sudo tee`, then pass its path to `wg set`; cleanup removes it. No protocol result has been obtained.


## Root-owned key formatting correction — 2026-11-29
- Commit `e8e403428eee02a798241dc670a65c8ee997c370` was stopped by rustfmt before Clippy or runtime tests; it wanted a multiline `TestNetwork` initializer. Applied the reported formatter layout. The `/run` key-file diagnostic remains untested.


## Hosted-runner WireGuard setup limitation — 2026-11-29
- Commit `7ac8a1394aa059ca8596d09c36da75874e597bab` passed rustfmt and Clippy, but the Linux runner again failed before handshake when `wg set` tried to open a root-owned mode-0600 key under `/run` (`fopen: Permission denied`). The attempt also established that creating the kernel WireGuard interface and route succeeds; failure is specifically config-file access by `wg`.
- Removed the privileged harness activation and package install from routine Desktop Core CI. The Linux-only integration test remains opt-in with `DEVPORTAL_WG_INTEROP=1` for a machine where `wg` can access its config. Ordinary CI skips it; no independent sustained-session result has been obtained.
- Continue to treat BoringTun 0.7.1 sustained-session behavior as unresolved. Do not rely on the skipped hosted test as validation; next step is to run the opt-in harness on a suitable Linux host or adapt it to configure the kernel peer via WireGuard generic netlink without `wg` file access.


## Generic-netlink WireGuard harness — 2026-11-29
- The hosted runner consistently denied `wg` configuration reads under `/tmp`, `/run` and `/dev/stdin`, so the independent test never reached handshake.
- Replaced `wg set` configuration in the opt-in Linux test with direct WireGuard generic-netlink messages for family lookup and device/peer setup. The private key stays in process memory; the ignored test is invoked separately as root after standard builds.
- Desktop Core CI now installs only `iproute2`, leaves the normal test suite unprivileged, then runs the ignored Linux interop test under sudo. The generic-netlink wire format and 190-second session have not yet passed CI; this is the active validation point.


- Static review removed the now-unused Base64 test import and fixed the family-name attribute to terminate with a NUL byte as required by generic netlink. CI is the next verification point.


- Corrected the family name terminator to an actual Rust NUL escape after reviewing the committed source representation. Awaiting CI.


## Generic-netlink formatting correction — 2026-11-29
- Commit `89a094efe5582e2fc7d690a396a1ab5b14ea56b4` reached Desktop Core formatting checks; rustfmt requested four line wraps in the new Linux netlink helper. Applied the exact formatter layout. Clippy and privileged test execution remain pending.


## Generic-netlink Clippy correction — 2026-11-29
- Commit `eed219c7d16c1a4dc765d6abde966b8dc789ad24` passed formatting; Clippy flagged the netlink attribute-padding loop's modulo check under the repository's Rust 1.100 toolchain. Changed it to `is_multiple_of(4)`. The runtime test has not run yet.


## Privileged test invocation correction — 2026-11-29
- The generic-netlink change passed formatting, Clippy, ordinary tests and release builds. CI then failed because running Cargo under sudo gave rustup a root home with no default toolchain.
- The workflow now runs the already-built ignored integration-test binary directly under sudo. This keeps Cargo/rustup under the runner user and grants root only to the test process; the generic-netlink setup and sustained traffic are now the pending CI check.


## Test-binary path correction — 2026-11-29
- Commit `9d6bd2a5d532fbcf00dd4c110bc6c82484f47350` passed standard Linux and Windows checks, but the privileged step assumed Cargo's output lived under `desktop/target`; this runner places the target directory elsewhere. The test itself did not start.
- Updated the workflow to ask Cargo for the test artifact path through its JSON compiler-artifact message, then execute that binary under sudo. The generic-netlink runtime test remains pending.


## WireGuard generic-netlink attribute correction — 2026-11-29
- Commit `647475804a198c1f4b2e23edc0a84006ca76a5c0` passed standard Linux/Windows checks and reached the root-run netlink request, where the kernel returned `EINVAL` during device configuration.
- Compared the request against the Linux WireGuard UAPI enum and corrected `WGDEVICE_A_PEERS` from attribute 9 to 8. The 190-second session still needs a successful fresh run.


- The first UAPI correction changed `WGDEVICE_A_PEERS` to 8 but the device listen-port attribute was also one too high. Corrected `WGDEVICE_A_LISTEN_PORT` to 6 (`FWMARK` is 7); the previous run still ended at kernel `EINVAL` before handshake.


## Sustained-session interoperability result — 2026-11-29
- Commit `bdb97f42146a39191924eead49470788c9d56120` is green across Desktop Core (Linux and Windows), Desktop App (Linux and Windows), iOS Simulator build and handoff enforcement. The opt-in Linux kernel WireGuard run passed: 1 test, 0 failures, 193.83 seconds.
- The test used a real independent Linux kernel WireGuard peer and generic-netlink configuration, with encrypted ICMP traffic and BoringTun timer updates. It crossed the reported 15–30 second failure window and the 120-second rekey boundary. It did not use a `wg` executable or persist key/config files.
- Remaining limits: single Linux runner/network configuration; no macOS ARM, NAT, TCP/smoltcp, cookie-load or `REJECT_AFTER_TIME` coverage; no iOS Network Extension or physical-iPhone validation. Keep BoringTun pinned and treat this as narrowed dependency risk, not proof of production suitability.
- The previous hosted-runner setup limitation is resolved for this test by configuring the kernel peer directly through generic netlink. The earlier troubleshooting entries above are retained as history.
- Recommended next task: physical-device validation of the already implemented local TLS P12 handoff. In parallel, real-account and interactive-vault validation remain open; the VPN design still needs platform integration work.

## Physical iPhone test preparation — 2026-11-29
- Confirmed the docs commit `1524f0dc76d01e4c99d1a43df2fb7f7919d00889` passed handoff enforcement, iOS Simulator build and Linux/Windows Tauri desktop builds. Desktop Core did not rerun for that docs-only change; its full Linux/Windows checks and the opt-in 193.83-second kernel WireGuard test passed on parent `bdb97f42146a39191924eead49470788c9d56120`.
- Updated `docs/PAIRING-PROTOCOL.md` with the physical-device procedure and positive/negative pass criteria; updated `desktop/README.md` to replace the stale “CI pending” status. The Ad Hoc workflow is manual and requires existing signing secrets plus a provisioning profile that includes the test iPhone's UDID.
- No physical iPhone is attached to this session, and the available GitHub connector exposes no workflow-dispatch action. The device run cannot be performed from this environment. Do not report the handoff as physically validated until a user runs the checklist and shares a sanitized result.
- Next action: install an Ad Hoc build on the registered iPhone, run the positive path and negative checks, then record device model/iOS version, desktop OS and sanitized outcomes. Never request or paste credentials, passwords, pairing tokens or fingerprints into chat.
