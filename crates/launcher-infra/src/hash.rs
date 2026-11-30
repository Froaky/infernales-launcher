//! Hashing adapters.

use launcher_app::ports::Sha1Hasher;
use launcher_domain::integrity::Sha1Hex;
use sha1::{Digest, Sha1};

/// [`Sha1Hasher`] backed by the `RustCrypto` `sha1` crate.
#[derive(Debug, Clone, Copy, Default)]
pub struct RustCryptoSha1;

impl Sha1Hasher for RustCryptoSha1 {
    fn sha1(&self, bytes: &[u8]) -> Sha1Hex {
        Sha1Hex::from_bytes(Sha1::digest(bytes).into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex_of(bytes: &[u8]) -> String {
        RustCryptoSha1.sha1(bytes).to_string()
    }

    #[test]
    fn matches_the_published_test_vectors() {
        // FIPS 180-2 examples.
        assert_eq!(hex_of(b""), "da39a3ee5e6b4b0d3255bfef95601890afd80709");
        assert_eq!(hex_of(b"abc"), "a9993e364706816aba3e25717850c26c9cd0d89d");
    }
}
