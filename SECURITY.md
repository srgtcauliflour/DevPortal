# Security policy

DevPortal manages credentials capable of authorizing Apple Developer account actions and code signing. Treat compromise as high impact.

- Never request Apple Account passwords or 2FA codes.
- Bring your own App Store Connect API keys; store .p8 material in OS secure storage.
- Keep signing private keys local.
- Never log API keys, private keys, CSR bodies, P12 bytes/passwords or profile contents.
- Use least-privilege roles and clearly show permission limitations.
- Confirm destructive operations with team/resource context and record secret-free audit events.
- Use TLS for optional peer connections and authenticated pairing.
- Do not enable remote listening by default.
- Encrypted backup/export requires explicit consent and key-rotation guidance.
- Telemetry off by default; no credentials or personal account data in crash reports.

Report vulnerabilities privately to the repository maintainer. Never attach real signing assets or credentials to issues.
