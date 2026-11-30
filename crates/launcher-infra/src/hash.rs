//! Hashing adapters. The only module that uses the `sha1` and `md-5` crates.

use std::io::{self, Read};

use launcher_app::ports::{Md5Hasher, Sha1Hasher};
use launcher_domain::integrity::Sha1Hex;
use md5::Md5;
use sha1::{Digest, Sha1};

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
