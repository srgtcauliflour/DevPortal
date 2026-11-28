# DevPortal for iOS

Native SwiftUI client. iPhone is intended to be a standalone Apple Developer management client.

Requirements: Xcode 16+ for the initial scaffold; deployment target selected after API and crypto compatibility testing. Use Keychain for API keys, CryptoKit/Security for supported primitives, and document picker/share sheet for exports.

API private keys are imported by the user and stored in Keychain. Never put credentials in source control, preferences, analytics or logs. Secure Enclave identities are non-exportable; P12 export requires a separate exportable software-key identity.

This SwiftUI source is a UI foundation only. Apple API calls and signing actions remain unimplemented until their tests and platform capability checks land.
