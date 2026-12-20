Vendored copy of `embedded-tls` 0.19.0 (MIT OR Apache-2.0, see LICENSE).

Changes from the published crate:

- `src/lib.rs`: re-export `CertificateRef`, `CertificateEntryRef` and `CertificateVerifyRef`.
  They appear in the public `TlsVerifier` trait but live in a private module, so a verifier
  could not be written outside the crate. `net/src/verify.rs` implements one.
- `Cargo.toml`: the test targets and dev-dependencies were removed.

Everything else is untouched.
