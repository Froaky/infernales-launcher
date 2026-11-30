//! Where each installed file goes, relative to the data folder.
//!
//! Follows `docs/PLANIFICACION.md` section 6.5: libraries, assets and version files live under
//! `shared/` so every instance reuses them. Every path is built from a fixed folder and parts
//! that are validated, so no remote name can place a file outside the data folder.

use crate::integrity::Sha1Hex;
use crate::relative_path::{RelativePath, RelativePathError};
use crate::version::VersionId;

/// Libraries shared by every instance.
pub const LIBRARIES: &str = "shared/libraries";
/// Asset index files.
pub const ASSET_INDEXES: &str = "shared/assets/indexes";
/// Asset objects, named by their hash.
pub const ASSET_OBJECTS: &str = "shared/assets/objects";
/// Logging configuration files, as the official launcher places them.
pub const LOG_CONFIGS: &str = "shared/assets/log_configs";
/// One folder per version, with its client jar.
pub const VERSIONS: &str = "shared/versions";
/// One folder per Java runtime component.
pub const RUNTIMES: &str = "shared/runtimes";

/// Number of hexadecimal digits of the hash used as the folder of an asset object.
const OBJECT_FOLDER_DIGITS: usize = 2;

/// A name from remote data cannot be used to build a path.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("the name {name} cannot be used in a file path")]
pub struct UnsafeName {
    /// The refused name.
    pub name: String,
}

/// `shared/libraries/<path>`.
///
/// # Errors
/// Never in practice: `path` is already sanitised. The result type keeps the layout free of
/// panics.
pub fn library(path: &RelativePath) -> Result<RelativePath, UnsafeName> {
    under(LIBRARIES, path.as_str())
}

/// `shared/versions/<id>/<id>.jar`.
///
/// # Errors
/// Returns [`UnsafeName`] when `id` is not a plain file name (for example `a/b` or `..`).
pub fn client_jar(id: &VersionId) -> Result<RelativePath, UnsafeName> {
    let id = segment(id.as_str())?;
    under(VERSIONS, &format!("{id}/{id}.jar"))
}

/// `shared/assets/indexes/<id>.json`.
///
/// # Errors
/// Returns [`UnsafeName`] when `id` is not a plain file name.
pub fn asset_index(id: &str) -> Result<RelativePath, UnsafeName> {
    let id = segment(id)?;
    under(ASSET_INDEXES, &format!("{id}.json"))
}

/// `shared/assets/objects/<first two digits>/<hash>`.
///
/// # Errors
/// Never in practice: a hash is always made of hexadecimal digits.
pub fn asset_object(hash: Sha1Hex) -> Result<RelativePath, UnsafeName> {
    under(ASSET_OBJECTS, &object_path(hash))
}

/// `<first two digits>/<hash>`, the path of an object both on disk and on Mojang's servers.
#[must_use]
pub fn object_path(hash: Sha1Hex) -> String {
    let hex = hash.to_string();
    let (folder, _) = hex.split_at(OBJECT_FOLDER_DIGITS);
    format!("{folder}/{hex}")
}

/// `shared/assets/log_configs/<file>`.
///
/// # Errors
/// Returns [`UnsafeName`] when `file` is not a plain file name.
pub fn log_config(file: &str) -> Result<RelativePath, UnsafeName> {
    let file = segment(file)?;
    under(LOG_CONFIGS, file.as_str())
}

/// `shared/runtimes/<component>`.
///
/// # Errors
/// Returns [`UnsafeName`] when `component` is not a plain folder name.
pub fn runtime(component: &str) -> Result<RelativePath, UnsafeName> {
    let component = segment(component)?;
    under(RUNTIMES, component.as_str())
}

fn segment(name: &str) -> Result<RelativePath, UnsafeName> {
    RelativePath::parse_segment(name).map_err(|_| unsafe_name(name))
}

fn under(folder: &str, rest: &str) -> Result<RelativePath, UnsafeName> {
    RelativePath::parse(&format!("{folder}/{rest}"))
        .map_err(|_: RelativePathError| unsafe_name(rest))
}

fn unsafe_name(name: &str) -> UnsafeName {
    UnsafeName {
        name: name.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HASH: &str = "ed5d8789ed29872ea2ef1c348302b0c55e3f3468";

    #[test]
    fn places_the_client_jar_in_its_version_folder() {
        let id = VersionId::parse("1.20.1").unwrap();
        assert_eq!(
            client_jar(&id).unwrap().as_str(),
            "shared/versions/1.20.1/1.20.1.jar"
        );
    }

    #[test]
    fn refuses_version_ids_that_would_leave_their_folder() {
        for raw in ["../evil", "a/b", "..", "C:evil"] {
            let id = VersionId::parse(raw).unwrap();
            assert!(client_jar(&id).is_err(), "{raw}");
        }
    }

    #[test]
    fn places_asset_objects_under_the_first_two_digits_of_their_hash() {
        let hash = Sha1Hex::parse(HASH).unwrap();
        assert_eq!(
            asset_object(hash).unwrap().as_str(),
            format!("shared/assets/objects/ed/{HASH}")
        );
    }

    #[test]
    fn places_indexes_libraries_and_log_configs() {
        let library_path = RelativePath::parse("org/a/1/a-1.jar").unwrap();
        assert_eq!(
            library(&library_path).unwrap().as_str(),
            "shared/libraries/org/a/1/a-1.jar"
        );
        assert_eq!(
            asset_index("17").unwrap().as_str(),
            "shared/assets/indexes/17.json"
        );
        assert_eq!(
            log_config("client-1.12.xml").unwrap().as_str(),
            "shared/assets/log_configs/client-1.12.xml"
        );
    }

    #[test]
    fn refuses_unsafe_index_and_log_names() {
        assert!(asset_index("../17").is_err());
        assert!(log_config("..").is_err());
        assert!(log_config("a\\b.xml").is_err());
    }
}
