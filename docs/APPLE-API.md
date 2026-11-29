# App Store Connect API integration notes

## iPhone client
The iOS client calls Apple's App Store Connect API directly over HTTPS. It creates short-lived ES256 bearer JWTs on device using the imported .p8 private key. JWTs use the connection's Key ID and Issuer ID, audience `appstoreconnect-v1`, and a short expiration.

The initial read-only inventory uses GET `/v1/devices`, `/v1/certificates`, `/v1/profiles` and `/v1/bundleIds`. Apple key role and access determine which resources are visible. A 403 is a permission issue, not a reason to proxy through another account.

## Desktop client
The Rust core now includes a direct, read-only App Store Connect client:
- Validates imported PKCS#8 P-256 PEM keys before use.
- Creates ES256 JWTs with `kid`, `iss`, `iat`, `exp` (+600 seconds) and `aud=appstoreconnect-v1`.
- Uses HTTPS only, a fixed Apple API origin, 30-second request timeout and disabled redirects.
- Reads devices, certificates, profiles and Bundle IDs; follows only HTTPS pagination links on `api.appstoreconnect.apple.com` under `/v1/`.
- Caps pagination at 20 pages and 4,000 resources per collection.
- Does not expose response bodies or Apple error details in errors, and never logs credentials.

The client is a Rust library capability at this stage. It is not yet connected to desktop account UI, an OS credential vault or Tauri commands. Do not persist a .p8 key in frontend/browser storage. Linux Secret Service and Windows Credential Manager adapters are the next integration step.

Apple's API does not provide a general-purpose endpoint to enumerate every Developer Team the current user belongs to. Users create a labelled connection per API key/team context. This milestone does not create, update, revoke or delete Apple resources, and has not yet been validated against a live Apple account.
