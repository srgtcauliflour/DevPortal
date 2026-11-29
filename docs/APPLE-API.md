# App Store Connect API integration notes

## iPhone client
The iOS client calls Apple's App Store Connect API directly over HTTPS. It creates short-lived ES256 bearer JWTs on device using the imported .p8 private key. JWTs use the connection's Key ID and Issuer ID, audience `appstoreconnect-v1`, and a short expiration.

The initial read-only inventory uses GET `/v1/devices`, `/v1/certificates`, `/v1/profiles` and `/v1/bundleIds`. Apple key role and access determine which resources are visible. A 403 is a permission issue, not a reason to proxy through another account.

## Desktop client
The Rust core includes a direct, read-only App Store Connect client:
- Validates imported PKCS#8 P-256 PEM keys before use.
- Creates ES256 JWTs with `kid`, `iss`, `iat`, `exp` (+600 seconds) and `aud=appstoreconnect-v1`.
- Uses HTTPS only, a fixed Apple API origin, 30-second request timeout and disabled redirects.
- Reads devices, certificates, profiles and Bundle IDs; follows only HTTPS pagination links on `api.appstoreconnect.apple.com` under `/v1/`.
- Caps pagination at 20 pages and 4,000 resources per collection.
- Does not expose response bodies or Apple error details in errors, and never logs credentials.

The desktop Rust core now also includes a native credential vault adapter using the OS credential store: Windows Credential Manager on Windows and Secret Service on Linux. It stores binary .p8 bytes under a fixed DevPortal service namespace and a validated per-connection ID. Retrieval returns a zeroizing buffer. A missing or locked store is an error; there is no plaintext fallback. The native vault adapter is compile/unit-test validated but has not yet been exercised interactively against a logged-in desktop keychain or D-Bus session.

Desktop account import, read-only inventory, P-256 CSR generation and certificate issuance are connected to Tauri commands and the local UI. The CSR is stored in the OS vault alongside its key; the frontend cannot substitute a different CSR. The user must explicitly confirm before POST `/v1/certificates`. The client supports `IOS_DEVELOPMENT` and `IOS_DISTRIBUTION`, sends the PEM CSR text as `csrContent`, calls `GET /v1/certificates/{id}` with an explicit `fields[certificates]` selector for `certificateContent`, decodes the returned base64 DER certificate, verifies its P-256 public key matches the local private key, then stores the verified certificate in a separate OS-vault namespace. This flow still requires CI completion and live Apple-account validation. Do not persist any private key in frontend/browser storage.

Apple's API does not provide a general-purpose endpoint to enumerate every Developer Team the current user belongs to. Users create a labelled connection per API key/team context. Certificate creation is a production-changing Apple operation and occurs only after an explicit user confirmation. Other Apple resource writes are not yet implemented. The certificate flow has not yet been validated against a live Apple account.
