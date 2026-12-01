//! Hashing adapters. The only module that uses the `sha1`, `sha2` and `md-5` crates.

use std::io::{self, Read};

use launcher_app::ports::{Md5Hasher, Sha1Hasher, Sha512Hasher};
use launcher_domain::integrity;
use launcher_domain::integrity::{Sha1Hex, Sha512Hex};
use md5::Md5;
use sha1::{Digest, Sha1};
use sha2::Sha512;

/// Size of the buffer used to hash a file from disk.
const READ_BUFFER: usize = 64 * 1024;

/// [`Sha1Hasher`] backed by the `RustCrypto` `sha1` crate.
#[derive(Debug, Clone, Copy, Default)]
pub struct RustCryptoSha1;

impl Sha1Hasher for RustCryptoSha1 {
    fn sha1(&self, bytes: &[u8]) -> Sha1Hex {
        Sha1Hex::from_bytes(Sha1::digest(bytes).into())
    }
}

/// A SHA-1 computed piece by piece, so data is hashed while it streams.
#[derive(Debug, Clone, Default)]
pub struct IncrementalSha1(Sha1);

impl IncrementalSha1 {
    /// A digest of nothing yet.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds `bytes` to the digest.
    pub fn update(&mut self, bytes: &[u8]) {
        self.0.update(bytes);
    }

    /// The digest of everything added.
    #[must_use]
    pub fn finish(self) -> Sha1Hex {
        Sha1Hex::from_bytes(self.0.finalize().into())
    }
}

/// [`Sha512Hasher`] backed by the `RustCrypto` `sha2` crate.
#[derive(Debug, Clone, Copy, Default)]
pub struct RustCryptoSha512;

impl Sha512Hasher for RustCryptoSha512 {
    fn sha512(&self, bytes: &[u8]) -> Sha512Hex {
        Sha512Hex::from_bytes(Sha512::digest(bytes).into())
    }
}

/// A digest computed piece by piece with the algorithm of the digest it must match, so a
/// download is hashed while it streams whichever hash its source publishes.
#[derive(Debug, Clone)]
pub enum IncrementalDigest {
    /// Computing a SHA-1.
    Sha1(IncrementalSha1),
    /// Computing a SHA-512.
    Sha512(Sha512),
}

impl IncrementalDigest {
    /// A digest of nothing yet, of the same algorithm as `expected`.
    #[must_use]
    pub fn matching(expected: &integrity::Digest) -> Self {
        match expected {
            integrity::Digest::Sha1(_) => Self::Sha1(IncrementalSha1::new()),
            integrity::Digest::Sha512(_) => Self::Sha512(Sha512::new()),
        }
    }

    /// Adds `bytes` to the digest.
    pub fn update(&mut self, bytes: &[u8]) {
        match self {
            Self::Sha1(digest) => digest.update(bytes),
            Self::Sha512(digest) => Digest::update(digest, bytes),
        }
    }

    /// The digest of everything added.
    #[must_use]
    pub fn finish(self) -> integrity::Digest {
        match self {
            Self::Sha1(digest) => integrity::Digest::Sha1(digest.finish()),
            Self::Sha512(digest) => {
                integrity::Digest::Sha512(Sha512Hex::from_bytes(digest.finalize().into()))
            }
        }
    }
}

/// The SHA-1 of everything `reader` yields, read with a fixed buffer.
///
/// # Errors
/// Returns the error of `reader`.
pub fn sha1_of_reader(mut reader: impl Read) -> io::Result<Sha1Hex> {
    let mut digest = IncrementalSha1::new();
    let mut buffer = vec![0; READ_BUFFER];
    loop {
        let read = reader.read(&mut buffer)?;
        if read == 0 {
            return Ok(digest.finish());
        }
        digest.update(&buffer[..read]);
    }
}

/// [`Md5Hasher`] backed by the `md-5` crate.
#[derive(Debug, Clone, Copy, Default)]
pub struct RustCryptoMd5;

impl Md5Hasher for RustCryptoMd5 {
    fn md5(&self, bytes: &[u8]) -> [u8; 16] {
        Md5::digest(bytes).into()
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

    #[test]
    fn matches_the_published_sha512_test_vectors() {
        // FIPS 180-2 examples.
        let hex = |bytes: &[u8]| RustCryptoSha512.sha512(bytes).to_string();
        assert_eq!(
            hex(b"abc"),
            "ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f"
        );
        assert_eq!(
            hex(b""),
            "cf83e1357eefb8bdf1542850d66d8007d620e4050b5715dc83f4a921d36ce9ce47d0d13c5d85f2b0ff8318d2877eec2f63b931bd47417a81a538327af927da3e"
        );
    }

    #[test]
    fn hashing_in_pieces_matches_hashing_at_once_for_either_algorithm() {
        let sha1 = integrity::Digest::Sha1(RustCryptoSha1.sha1(b"abc"));
        let sha512 = integrity::Digest::Sha512(RustCryptoSha512.sha512(b"abc"));
        for expected in [sha1, sha512] {
            let mut digest = IncrementalDigest::matching(&expected);
            digest.update(b"a");
            digest.update(b"bc");
            assert_eq!(digest.finish(), expected);
        }
    }

    #[test]
    fn computes_the_md5_test_vectors_of_rfc_1321() {
        let hex = |bytes: &[u8]| -> String {
            RustCryptoMd5
                .md5(bytes)
                .iter()
                .fold(String::new(), |text, byte| text + &format!("{byte:02x}"))
        };
        assert_eq!(hex(b""), "d41d8cd98f00b204e9800998ecf8427e");
        assert_eq!(hex(b"abc"), "900150983cd24fb0d6963f7d28e17f72");
    }

    #[test]
    fn derives_the_offline_uuids_minecraft_uses() {
        // Expected values computed outside this code base (Python's hashlib).
        let cases = [
            ("Notch", "b50ad385-829d-3141-a216-7e7d7539ba7f"),
            ("Steve_01", "e4270dab-5764-390b-8cc6-0cf94d9aeee9"),
            ("jeb_", "a762f560-4fce-3236-812a-b80efff0b62b"),
        ];
        for (name, uuid) in cases {
            let name = launcher_domain::account::PlayerName::parse(name).unwrap();
            let account = launcher_app::accounts::offline_account(name, &RustCryptoMd5);
            assert_eq!(account.uuid().to_string(), uuid);
        }
    }

    #[test]
    fn hashing_in_pieces_matches_hashing_at_once() {
        let mut digest = IncrementalSha1::new();
        digest.update(b"a");
        digest.update(b"bc");
        assert_eq!(digest.finish(), RustCryptoSha1.sha1(b"abc"));
    }

    #[test]
    fn hashes_a_reader_larger_than_the_buffer() {
        let content = vec![7_u8; READ_BUFFER * 2 + 3];
        let digest = sha1_of_reader(content.as_slice()).unwrap();
        assert_eq!(digest, RustCryptoSha1.sha1(&content));
    }
}
