# DevPortal for iOS

Native SwiftUI client. The iPhone is designed to operate independently for supported Apple Developer account, key and signing workflows.

Requirements: Xcode 16+ for the initial scaffold; deployment target selected after API and crypto compatibility testing. Use Keychain for API keys and generated private keys, CryptoKit for supported cryptographic primitives, and native share/document interfaces for exports.

API private keys are imported by the user and stored in Keychain. Generated P-256 software signing keys are also stored in device-only Keychain items. CSR exports contain only the public certificate request, never the private key. Secure Enclave identities are non-exportable; P12 export requires a separate exportable software-key identity.

The certificate request implementation creates a PKCS#10 request using ECDSA P-256/SHA-256. The client can request Apple Development and Distribution certificates through App Store Connect and verifies the returned certificate public key against the local private key before persisting it. This API flow still requires validation with a real developer account. Password-protected P12 export is not implemented yet. The iPhone app can create iOS Development and Ad Hoc provisioning profiles through the App Store Connect API, using a selected App ID, certificate and registered devices, then export Apple's returned .mobileprovision data. Profile files are retained in device-only Keychain with metadata and resource associations. Profile creation changes the connected Apple Developer account and requires appropriate API permissions; real-account validation remains pending.

Never put credentials in source control, preferences, analytics or logs.


The Signing Package Builder combines an imported password-protected P12, a saved provisioning profile and a JSON manifest in a ZIP archive. Before export, it checks profile expiry and device association and retrieves the selected Apple certificate from the connected account to verify the P12 certificate fingerprint. The P12 password is never stored or included in the archive. CMS payload parsing and full installability validation remain future work.
