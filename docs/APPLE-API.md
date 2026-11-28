# App Store Connect API integration notes

The iOS client calls Apple's App Store Connect API directly over HTTPS. It creates short-lived ES256 bearer JWTs on device using the imported .p8 private key. JWTs use the connection's Key ID and Issuer ID, audience appstoreconnect-v1, and a short expiration.

The initial read-only inventory uses:
- GET /v1/devices
- GET /v1/certificates
- GET /v1/profiles
- GET /v1/bundleIds

The API key's role and access determine which endpoints/resources are available. A 403 is surfaced as a permission error; DevPortal must not ask users to share keys or proxy through a maintainer account.

Apple's API does not provide a general-purpose endpoint to enumerate every Developer Team the current user belongs to. The user creates a labelled connection per API key/team context and DevPortal scopes inventory to that connection. Do not invent a team-listing endpoint.

This initial client fetches inventory only. It does not create, update, revoke or delete Apple resources.
