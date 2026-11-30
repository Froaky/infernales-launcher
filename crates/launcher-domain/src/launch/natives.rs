//! Native libraries (DLL, `.so`, `.dylib`) that must be unpacked before the game starts.
//!
//! There are two families in Mojang's files:
//!
//! - **Up to 1.18**: a library lists `natives` per system and points to a classifier jar
//!   (`...-natives-windows.jar`), with `extract.exclude` (usually `META-INF/`). The launcher
//!   unpacks that jar into the natives folder of the version.
//! - **1.19 and later**: natives are ordinary libraries (`org.lwjgl:lwjgl:3.3.1:natives-windows`)
//!   with rules per system. They go on the classpath and LWJGL unpacks them itself into the
//!   folder the JVM arguments name; the launcher only provides the folder.

use crate::install::layout::{self, UnsafeName};
use crate::relative_path::RelativePath;
use crate::version::details::ResolvedVersion;
use crate::version::rules::Environment;

/// A jar of native libraries to unpack, and what to leave out of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NativeArchive {
    /// The jar, relative to the data folder.
    pub path: RelativePath,
    /// Prefixes of the entries that must not be unpacked (`META-INF/`).
    pub excludes: Vec<String>,
}

/// The native jars of the old family for this system. Empty for versions whose natives are
/// ordinary libraries.
///
/// # Errors
/// Returns [`UnsafeName`] if a library path cannot be placed (never in practice: library paths
/// are sanitised when the version is read).
pub fn native_archives(
    version: &ResolvedVersion,
    environment: &Environment,
) -> Result<Vec<NativeArchive>, UnsafeName> {
    version
        .libraries_for(environment)
        .filter_map(|library| {
            let artifact = library.native_artifact(environment)?;
            Some(layout::library(&artifact.path).map(|path| NativeArchive {
                path,
                excludes: library.extract_excludes.clone(),
            }))
        })
        .collect()
}

/// What to do with one entry of a native jar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EntryAction {
    /// Unpack it to this path, relative to the natives folder.
    Extract(RelativePath),
    /// Leave it out: a folder (they are created with their files) or an excluded entry.
    Skip,
}

/// An entry name that would escape the natives folder.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("the archive entry {name} is not a safe relative path")]
pub struct UnsafeEntry {
    /// The refused name.
    pub name: String,
}

/// Decides what to do with the entry `name` of an archive with `excludes`.
///
/// Every name goes through [`RelativePath`]: `..`, absolute paths, drive letters and
/// backslashes are refused, folders included, so one hostile entry stops the whole archive.
///
/// # Errors
/// Returns [`UnsafeEntry`] when the name is not a safe relative path.
pub fn entry_action(name: &str, excludes: &[String]) -> Result<EntryAction, UnsafeEntry> {
    let (path, is_folder) = match name.strip_suffix('/') {
        Some(folder) => (folder, true),
        None => (name, false),
    };
    let path = RelativePath::parse(path).map_err(|_| UnsafeEntry {
        name: name.to_owned(),
    })?;
    let is_excluded = excludes
        .iter()
        .any(|prefix| name.starts_with(prefix.as_str()));
    if is_folder || is_excluded {
        return Ok(EntryAction::Skip);
    }
    Ok(EntryAction::Extract(path))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn excludes() -> Vec<String> {
        vec!["META-INF/".to_owned()]
    }

    #[test]
    fn extracts_files_and_skips_folders_and_excluded_entries() {
        assert_eq!(
            entry_action("lwjgl64.dll", &excludes()),
            Ok(EntryAction::Extract(
                RelativePath::parse("lwjgl64.dll").unwrap()
            ))
        );
        assert_eq!(
            entry_action("META-INF/MANIFEST.MF", &excludes()),
            Ok(EntryAction::Skip)
        );
        assert_eq!(
            entry_action("META-INF/", &excludes()),
            Ok(EntryAction::Skip)
        );
        assert_eq!(entry_action("linux/x64/", &[]), Ok(EntryAction::Skip));
    }

    #[test]
    fn refuses_entries_that_would_leave_the_natives_folder() {
        for name in [
            "../evil.dll",
            "a/../../evil.dll",
            "/etc/evil.so",
            "C:/Windows/evil.dll",
            r"..\evil.dll",
            "../",
            "",
        ] {
            assert!(entry_action(name, &excludes()).is_err(), "{name}");
        }
    }
}
