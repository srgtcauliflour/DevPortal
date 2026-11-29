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

These capabilities are library-level only at this stage. They are not yet connected to desktop account UI or Tauri commands. Do not persist a .p8 key in frontend/browser storage. The next integration step is secure Tauri commands and native account UI.

Apple's API does not provide a general-purpose endpoint to enumerate every Developer Team the current user belongs to. Users create a labelled connection per API key/team context. This milestone does not create, update, revoke or delete Apple resources, and has not yet been validated against a live Apple account.
