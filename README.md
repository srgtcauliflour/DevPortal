# DevPortal

Open-source, local-first Apple Developer account and signing manager.

DevPortal is designed as three independent clients: native iPhone, Linux desktop and Windows desktop. Each client performs Apple Developer operations directly wherever technically supported. A PC companion is optional, never a prerequisite for ordinary account, device, certificate or profile management.

## Principles
- Standalone clients; no mandatory PC server or vendor-hosted backend.
- Bring your own App Store Connect API credentials.
- Multiple Apple Developer API connections and teams per local user.
- Secrets remain in the platform secure store.
- Open-source, auditable and community maintained.

## Platforms
| Client | Runtime | Secure storage |
|---|---|---|
| iPhone/iPad | Native SwiftUI | iOS Keychain |
| Linux | Desktop client | Secret Service/libsecret |
| Windows | Desktop client | Credential Manager / DPAPI |
| Optional companion | Local service only for desktop-only handoff | Host OS vault |

## Account setup
Each user imports their own App Store Connect API key, Key ID and Issuer ID. The private key is stored locally in the OS secure store. Users can add multiple connections and teams. DevPortal never asks for Apple Account passwords or 2FA codes and never sends API private keys to project infrastructure.

## Signing
A client generates an exportable software private key and CSR locally, submits only the CSR to Apple, receives the certificate, and packages the matching certificate/private key into a password-protected P12. Secure Enclave keys are non-exportable and cannot be used for P12 export. The UI must distinguish those identities.

Provisioning profiles use the selected team, App ID, certificate and eligible registered devices. Signing ZIPs may contain P12, mobileprovision and a manifest; never place P12 passwords or private keys in the manifest.

## API limitations
Apple API operations are capability-gated. Device registration, listing and status updates are supported; device removal is not available through the App Store Connect API and must be handed off to Apple's Developer website. Never simulate unsupported operations.

## Repository layout
- apps/ios: native SwiftUI client.
- apps/desktop: Linux/Windows client (planned).
- packages/domain: shared domain model and validation (planned).
- docs: architecture, account model, security and roadmap.

See docs/ROADMAP.md for implementation status. See SECURITY.md before reporting vulnerabilities.
