//! Port: computing SHA-1 digests to check downloaded data.

use launcher_domain::integrity::Sha1Hex;

/// Computes the SHA-1 digest of some bytes.
///
/// It is a port so the inner layers stay free of hashing crates; the implementation lives in
/// `launcher-infra`.
pub trait Sha1Hasher {
    /// The SHA-1 digest of `bytes`.
    fn sha1(&self, bytes: &[u8]) -> Sha1Hex;
}
