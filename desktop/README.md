# DevPortal desktop foundation

The desktop client is being built as a cross-platform Rust application core for Linux and Windows. This crate is the platform-neutral domain layer; it intentionally has no UI, network listener, credential storage or cryptographic implementation yet.

The first slice establishes a tested P12 task lifecycle and validates untrusted task metadata. Later slices add platform-specific encrypted credential vaults, direct Apple API access, key generation, PKCS#12 export, provisioning-profile inspection and authenticated iPhone handoff.

No hosted DevPortal backend, relay, telemetry service or third-party account provider is part of the design. Open-source implementation libraries may be used locally where needed, subject to review and interoperability testing; they are not external service dependencies.

## Local development

Install the stable Rust toolchain, then run:

    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test --workspace
    cargo build --workspace --release
