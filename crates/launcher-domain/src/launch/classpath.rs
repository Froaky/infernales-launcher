//! The classpath: every library jar of this system, then the client jar.

use crate::install::layout::{self, UnsafeName};
use crate::relative_path::RelativePath;
use crate::version::details::ResolvedVersion;
use crate::version::rules::Environment;

/// The jars of the classpath, relative to the data folder, in the order Java must see them:
/// the libraries allowed on this system (inherited ones after the version's own), without
/// repetitions, and the client jar last, as the official launcher does.
///
/// Native archives of the old format (`natives` with classifiers) are not on the classpath:
/// they are extracted. Natives published as ordinary libraries (`...:natives-windows`, 1.19
/// and later) are, and LWJGL unpacks them itself.
///
/// # Errors
/// Returns [`UnsafeName`] when the version id cannot be used as a folder name.
pub fn classpath(
    version: &ResolvedVersion,
    environment: &Environment,
) -> Result<Vec<RelativePath>, UnsafeName> {
    let mut entries: Vec<RelativePath> = Vec::new();
    for library in version.libraries_for(environment) {
        let Some(artifact) = &library.artifact else {
            continue;
        };
        let path = layout::library(&artifact.path)?;
        if !entries.contains(&path) {
            entries.push(path);
        }
    }
    if version.client.is_some() {
        entries.push(layout::client_jar(&version.client_version)?);
    }
    Ok(entries)
}
