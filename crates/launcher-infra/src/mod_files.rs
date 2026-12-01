//! The `mods` folder of each instance and the staging folder next to it.
//!
//! Nothing here opens, unpacks or runs a jar: they are listed by name and size, moved and
//! deleted. Every path comes from an [`InstanceId`] and a [`ModFileName`], both validated, so
//! no name from a mod source can place a file anywhere else.

use std::io;
use std::path::{Path, PathBuf};

use launcher_app::ports::{ModFiles, StagedMod, StorageError};
use launcher_domain::install::layout;
use launcher_domain::instance::InstanceId;
use launcher_domain::mods::{ListedJar, ModFileName};

use crate::files::resolve;

/// Suffix of the copy kept aside while a file of the same name is replaced.
const REPLACED_SUFFIX: &str = ".replaced";

/// [`ModFiles`] over the data folder.
#[derive(Debug, Clone)]
pub struct LocalModFiles {
    root: PathBuf,
}

impl LocalModFiles {
    /// The mods folders under `root`, the data folder.
    #[must_use]
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    fn folder(&self, instance: &InstanceId) -> Result<PathBuf, StorageError> {
        let relative = layout::instance_mods(instance.as_str()).map_err(|_| StorageError)?;
        Ok(resolve(&self.root, &relative))
    }

    fn staging(&self, instance: &InstanceId) -> Result<PathBuf, StorageError> {
        let relative =
            layout::instance_mods_staging(instance.as_str()).map_err(|_| StorageError)?;
        Ok(resolve(&self.root, &relative))
    }
}

impl ModFiles for LocalModFiles {
    fn list(&self, instance: &InstanceId) -> Result<Vec<ListedJar>, StorageError> {
        let entries = match std::fs::read_dir(self.folder(instance)?) {
            Ok(entries) => entries,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(_) => return Err(StorageError),
        };
        let mut jars = Vec::new();
        for entry in entries {
            let entry = entry.map_err(|_| StorageError)?;
            let metadata = entry.metadata().map_err(|_| StorageError)?;
            let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
                continue;
            };
            if metadata.is_file() && name.to_ascii_lowercase().ends_with(".jar") {
                jars.push(ListedJar {
                    name,
                    size: metadata.len(),
                });
            }
        }
        jars.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(jars)
    }

    fn publish(&self, instance: &InstanceId, files: &[StagedMod]) -> Result<(), StorageError> {
        let folder = self.folder(instance)?;
        std::fs::create_dir_all(&folder).map_err(|_| StorageError)?;
        let mut done = Vec::new();
        for file in files {
            let target = folder.join(file.name.as_str());
            let staged = resolve(&self.root, &file.staged);
            match move_in(&staged, &target) {
                Ok(moved) => done.push(moved),
                Err(error) => {
                    undo(done);
                    return Err(error);
                }
            }
        }
        // Everything arrived: the copies kept aside are not needed any more.
        for moved in done {
            if let Some(aside) = moved.aside {
                let _ = std::fs::remove_file(aside);
            }
        }
        Ok(())
    }

    fn remove(&self, instance: &InstanceId, names: &[ModFileName]) -> Result<(), StorageError> {
        let folder = self.folder(instance)?;
        for name in names {
            match std::fs::remove_file(folder.join(name.as_str())) {
                Ok(()) => {}
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(_) => return Err(StorageError),
            }
        }
        Ok(())
    }

    fn clear_staging(&self, instance: &InstanceId) -> Result<(), StorageError> {
        match std::fs::remove_dir_all(self.staging(instance)?) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(_) => Err(StorageError),
        }
    }
}

/// A file that reached the mods folder, and the file it replaced, kept aside until the rest
/// arrive.
struct Moved {
    target: PathBuf,
    aside: Option<PathBuf>,
}

/// Moves `staged` to `target`. A file already there is kept aside first, so the move can be
/// undone.
fn move_in(staged: &Path, target: &Path) -> Result<Moved, StorageError> {
    let aside = if target.exists() {
        let mut name = target.as_os_str().to_owned();
        name.push(REPLACED_SUFFIX);
        let aside = PathBuf::from(name);
        std::fs::rename(target, &aside).map_err(|_| StorageError)?;
        Some(aside)
    } else {
        None
    };
    if std::fs::rename(staged, target).is_err() {
        if let Some(aside) = &aside {
            let _ = std::fs::rename(aside, target);
        }
        return Err(StorageError);
    }
    Ok(Moved {
        target: target.to_owned(),
        aside,
    })
}

/// Puts the folder back as it was before the files that arrived.
fn undo(done: Vec<Moved>) {
    for moved in done.into_iter().rev() {
        let _ = std::fs::remove_file(&moved.target);
        if let Some(aside) = moved.aside {
            let _ = std::fs::rename(aside, moved.target);
        }
    }
}

#[cfg(test)]
#[path = "mod_files_tests.rs"]
mod tests;
