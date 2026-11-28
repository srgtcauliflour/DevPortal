# Account and team model

DevPortal is public open-source software, not a shared Apple Developer account service. Each person uses their own Apple Developer membership and API credentials.

- Local profile: one OS/iOS app profile; no DevPortal cloud identity.
- Apple API connection: user-imported App Store Connect API key stored in the platform vault.
- Team context: Developer Team selected for an operation, associated with its connection and permission snapshot.
- Resource: device, certificate, identifier, profile or capability scoped to a team context.
- Signing identity: Apple-issued certificate plus matching private key, including exportability and storage location.

A user may add multiple API connections, including multiple teams or separate keys for one team. Show the active connection and team prominently. Before create, update, deactivate or revoke, show the exact team and resource.

On shared computers, each OS user gets a separate data directory and vault namespace. Do not implement a global shared credential store. A future managed multi-user server would require explicit identities, tenant isolation, authorization and audit controls; it is outside the standalone default.

Import API private keys via document picker/file chooser, copy into secure storage, validate with a non-destructive API request, then offer to delete the temporary imported file. Never send key material to project servers or telemetry.
