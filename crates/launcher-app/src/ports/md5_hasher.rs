//! Port: computing MD5 digests, which Minecraft uses to derive offline UUIDs.

/// Computes the MD5 digest of some bytes.
///
/// MD5 is not used for security here: it only reproduces the UUID that the game and servers
/// derive from a player name.
pub trait Md5Hasher {
    /// The 16-byte digest of `bytes`.
    fn md5(&self, bytes: &[u8]) -> [u8; 16];
}
