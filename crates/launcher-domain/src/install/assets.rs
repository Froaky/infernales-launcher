//! The game's assets (sounds, languages, textures): an index lists objects named by their hash.

use crate::integrity::Sha1Hex;

use super::layout::object_path;

/// Where Mojang serves asset objects.
pub const ASSET_OBJECTS_URL: &str = "https://resources.download.minecraft.net";

/// One object of an asset index.
///
/// Only the hash and the size are kept: the object is stored and fetched by its hash, so the
/// names in the index never become paths here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AssetObject {
    /// SHA-1 of the object, which is also its name.
    pub hash: Sha1Hex,
    /// Size in bytes.
    pub size: u64,
}

impl AssetObject {
    /// `https://resources.download.minecraft.net/<first two digits>/<hash>`.
    #[must_use]
    pub fn url(&self) -> String {
        format!("{ASSET_OBJECTS_URL}/{}", object_path(self.hash))
    }
}

/// The content of an asset index file.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AssetIndex {
    /// The objects, in the order of the file. Several names may share one object.
    pub objects: Vec<AssetObject>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_the_url_of_an_object_from_its_hash() {
        let object = AssetObject {
            hash: Sha1Hex::parse("bdf48ef6b5d0d23bbb02e17d04865216179f510a").unwrap(),
            size: 9,
        };
        assert_eq!(
            object.url(),
            "https://resources.download.minecraft.net/bd/bdf48ef6b5d0d23bbb02e17d04865216179f510a"
        );
    }
}
