//! [`NativesExtractor`] that unpacks native jars with the `zip` crate.
//!
//! Every entry name goes through [`entry_action`], the single sanitisation of the domain:
//! one name with `..`, an absolute path or a drive letter refuses the whole archive. Links
//! are refused too. The files are unpacked into a staging folder next to the destination,
//! which replaces it only when everything was unpacked, so a failure leaves the previous
//! natives in place. Sizes are capped, so a hostile archive cannot fill the disk.
//!
//! A folder that already holds every file of the same archives is left alone (see
//! [`crate::natives_manifest`]): a game that is running keeps files of it open, and replacing
//! the folder under it fails half way.

use std::fs::File;
use std::io::{self, BufReader, Read};
use std::path::{Path, PathBuf};

use launcher_app::ports::{NativesError, NativesExtractor};
use launcher_domain::launch::{EntryAction, NativeArchive, entry_action};
use launcher_domain::relative_path::RelativePath;
use zip::ZipArchive;

use crate::files::resolve;
use crate::natives_manifest::{FILE_NAME, Manifest};

/// Largest single file accepted: the biggest real native library is a few MB.
const ENTRY_LIMIT: u64 = 64 * 1024 * 1024;
/// Largest total unpacked from one archive.
const ARCHIVE_LIMIT: u64 = 256 * 1024 * 1024;
/// Suffix of the staging folder.
const STAGING_SUFFIX: &str = ".part";

/// Size caps for the unpacked content.
#[derive(Debug, Clone, Copy)]
struct Limits {
    entry: u64,
    archive: u64,
}

/// Unpacks native jars from the data folder.
#[derive(Debug, Clone)]
pub struct ZipNativesExtractor {
    root: PathBuf,
    limits: Limits,
}

impl ZipNativesExtractor {
    /// Works on the data folder `root`.
    #[must_use]
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self {
            root: root.into(),
            limits: Limits {
                entry: ENTRY_LIMIT,
                archive: ARCHIVE_LIMIT,
            },
        }
    }

    fn unpack(
        &self,
        archive: &NativeArchive,
        staging: &Path,
        manifest: &mut Manifest,
    ) -> Result<(), NativesError> {
        let unreadable = || NativesError::Unreadable {
            archive: archive.path.clone(),
        };
        let file = File::open(resolve(&self.root, &archive.path)).map_err(|_| unreadable())?;
        let mut zip = ZipArchive::new(BufReader::new(file)).map_err(|_| unreadable())?;
        let mut total = 0_u64;
        for position in 0..zip.len() {
            let mut entry = zip.by_index(position).map_err(|_| unreadable())?;
            let name = entry.name().map_err(|_| unreadable())?.into_owned();
            let unsafe_entry = || NativesError::UnsafeEntry {
                archive: archive.path.clone(),
                entry: name.clone(),
            };
            if entry.is_symlink() {
                return Err(unsafe_entry());
            }
            let EntryAction::Extract(path) =
                entry_action(&name, &archive.excludes).map_err(|_| unsafe_entry())?
            else {
                continue;
            };
            let written = self.write_entry(&mut entry, &resolve(staging, &path), archive)?;
            manifest.record(&path, written);
            total += written;
            if total > self.limits.archive {
                return Err(too_large(archive));
            }
        }
        Ok(())
    }

    /// Writes one entry, refusing it as soon as it passes the entry limit.
    fn write_entry(
        &self,
        entry: &mut impl Read,
        destination: &Path,
        archive: &NativeArchive,
    ) -> Result<u64, NativesError> {
        if let Some(folder) = destination.parent() {
            std::fs::create_dir_all(folder).map_err(|_| NativesError::Storage)?;
        }
        let mut output = File::create(destination).map_err(|_| NativesError::Storage)?;
        let mut capped = entry.take(self.limits.entry + 1);
        let written = io::copy(&mut capped, &mut output).map_err(|_| NativesError::Unreadable {
            archive: archive.path.clone(),
        })?;
        if written > self.limits.entry {
            return Err(too_large(archive));
        }
        Ok(written)
    }
}

impl NativesExtractor for ZipNativesExtractor {
    fn extract(
        &self,
        archives: &[NativeArchive],
        destination: &RelativePath,
    ) -> Result<(), NativesError> {
        let target = resolve(&self.root, destination);
        let mut manifest = Manifest::new(archives);
        if manifest.is_intact_in(&target) {
            return Ok(());
        }
        let staging = staging_folder(&target);
        remove_folder(&staging)?;
        std::fs::create_dir_all(&staging).map_err(|_| NativesError::Storage)?;
        let unpacked = archives
            .iter()
            .try_for_each(|archive| self.unpack(archive, &staging, &mut manifest))
            .and_then(|()| {
                std::fs::write(staging.join(FILE_NAME), manifest.render())
                    .map_err(|_| NativesError::Storage)
            });
        if let Err(error) = unpacked {
            // The staging folder is useless after a failure; the error that matters is the
            // one of the archive.
            let _ = remove_folder(&staging);
            return Err(error);
        }
        remove_folder(&target)?;
        std::fs::rename(&staging, &target).map_err(|_| NativesError::Storage)
    }
}

fn staging_folder(target: &Path) -> PathBuf {
    let mut name = target.as_os_str().to_owned();
    name.push(STAGING_SUFFIX);
    PathBuf::from(name)
}

fn remove_folder(folder: &Path) -> Result<(), NativesError> {
    match std::fs::remove_dir_all(folder) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(_) => Err(NativesError::Storage),
    }
}

fn too_large(archive: &NativeArchive) -> NativesError {
    NativesError::TooLarge {
        archive: archive.path.clone(),
    }
}

#[cfg(test)]
#[path = "natives_tests.rs"]
mod tests;
