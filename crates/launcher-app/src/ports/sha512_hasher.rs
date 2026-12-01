//! Port: computing SHA-512 digests to check downloaded mods.

use launcher_domain::integrity::Sha512Hex;

/// Computes the SHA-512 digest of some bytes.
///
/// Like [`Sha1Hasher`](super::Sha1Hasher), it is a port so the inner layers stay free of
/// hashing crates; the implementation lives in `launcher-infra`.
pub trait Sha512Hasher {
    /// The SHA-512 digest of `bytes`.
    fn sha512(&self, bytes: &[u8]) -> Sha512Hex;
}
