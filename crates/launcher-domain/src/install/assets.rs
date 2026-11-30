//! The game's assets (sounds, languages, textures): an index lists objects named by their hash.

use crate::integrity::Sha1Hex;
use crate::relative_path::RelativePath;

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

/// How the game expects to find the assets of an index.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AssetLayout {
    /// By hash, in `assets/objects/` (1.7.3 and later).
    #[default]
    Hashed,
    /// By name, in a copy under `assets/virtual/<index>/` (`"virtual": true`, the `legacy`
    /// index of 1.6 to 1.7.2).
    Virtual,
    /// By name, in the game folder's `resources/` (`"map_to_resources": true`, before 1.6).
    MapToResources,
}

/// An object together with the name the game looks it up by, for the layouts by name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamedAsset {
    /// The name, already checked to be a safe relative path.
    pub name: RelativePath,
    /// The object it refers to.
    pub object: AssetObject,
}

/// The content of an asset index file.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AssetIndex {
    /// The objects, in the order of the file. Several names may share one object.
    pub objects: Vec<AssetObject>,
    /// How the game finds them.
    pub layout: AssetLayout,
    /// Every name with its object, only for the layouts by name ([`AssetLayout::Hashed`] keeps
    /// none, so its names never become paths).
    pub named: Vec<NamedAsset>,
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
