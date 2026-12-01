//! Ports: the mods of an instance, on disk.

use launcher_domain::instance::InstanceId;
use launcher_domain::mods::{InstalledMods, ListedJar, ModFileName};
use launcher_domain::relative_path::RelativePath;

use super::StorageError;

/// Keeps what Infernales installed in each instance (`instances/<id>/mods.json` on disk).
///
/// Writing is atomic: a crash never leaves a half-written list. A list written by a newer
/// launcher is never read or overwritten.
pub trait InstanceModsStore: Sync {
    /// The mods Infernales installed in `instance`. An instance that never had any has an
    /// empty list.
    ///
    /// # Errors
    /// Returns a [`ModsStoreError`] when the list is damaged, newer, or cannot be read.
    fn load(&self, instance: &InstanceId) -> Result<InstalledMods, ModsStoreError>;

    /// Replaces the list of `instance`.
    ///
    /// # Errors
    /// Returns [`ModsStoreError::Storage`] when it cannot be written.
    fn save(&self, instance: &InstanceId, mods: &InstalledMods) -> Result<(), ModsStoreError>;

    /// Gives `to` a copy of the list of `from`, for a duplicated instance. Nothing happens if
    /// `from` has no list.
    ///
    /// # Errors
    /// Returns a [`ModsStoreError`] when the list cannot be read or the copy cannot be written.
    fn copy(&self, from: &InstanceId, to: &InstanceId) -> Result<(), ModsStoreError>;
}

impl<M: InstanceModsStore + ?Sized> InstanceModsStore for &M {
    fn load(&self, instance: &InstanceId) -> Result<InstalledMods, ModsStoreError> {
        (**self).load(instance)
    }

    fn save(&self, instance: &InstanceId, mods: &InstalledMods) -> Result<(), ModsStoreError> {
        (**self).save(instance, mods)
    }

    fn copy(&self, from: &InstanceId, to: &InstanceId) -> Result<(), ModsStoreError> {
        (**self).copy(from, to)
    }
}

/// Why the list of mods of an instance cannot be read or written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ModsStoreError {
    /// The list is not in the expected format.
    #[error("the list of installed mods is damaged")]
    Corrupt,
    /// The list was written by a newer launcher.
    #[error("the list of installed mods uses the newer format {version}")]
    UnsupportedSchema {
        /// The format version found.
        version: u32,
    },
    /// The data folder cannot be read or written.
    #[error("the data folder could not be read or written")]
    Storage,
}

/// A verified file waiting in the staging folder, and the name it gets in the mods folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StagedMod {
    /// Where the downloader left it, relative to the data folder.
    pub staged: RelativePath,
    /// Its name in the `mods` folder.
    pub name: ModFileName,
}

/// The `mods` folder of the game and the staging folder next to it.
///
/// Nothing here opens, unpacks or runs a jar: they are only listed, moved and deleted.
pub trait ModFiles: Sync {
    /// The `.jar` files in the `mods` folder of `instance`, whoever put them there. An
    /// instance without the folder has none.
    ///
    /// # Errors
    /// Returns [`StorageError`] when the folder cannot be read.
    fn list(&self, instance: &InstanceId) -> Result<Vec<ListedJar>, StorageError>;

    /// Moves every staged file to the `mods` folder under its name, **all or nothing**: when
    /// one cannot be moved, those already moved are put away again. A file with the same name
    /// is replaced.
    ///
    /// # Errors
    /// Returns [`StorageError`] when a file cannot be moved.
    fn publish(&self, instance: &InstanceId, files: &[StagedMod]) -> Result<(), StorageError>;

    /// Deletes these files from the `mods` folder. A file that is already gone is not an
    /// error.
    ///
    /// # Errors
    /// Returns [`StorageError`] when a file cannot be deleted.
    fn remove(&self, instance: &InstanceId, names: &[ModFileName]) -> Result<(), StorageError>;

    /// Deletes the staging folder with whatever a failed or cancelled install left in it.
    ///
    /// # Errors
    /// Returns [`StorageError`] when it cannot be deleted.
    fn clear_staging(&self, instance: &InstanceId) -> Result<(), StorageError>;
}

impl<F: ModFiles + ?Sized> ModFiles for &F {
    fn list(&self, instance: &InstanceId) -> Result<Vec<ListedJar>, StorageError> {
        (**self).list(instance)
    }

    fn publish(&self, instance: &InstanceId, files: &[StagedMod]) -> Result<(), StorageError> {
        (**self).publish(instance, files)
    }

    fn remove(&self, instance: &InstanceId, names: &[ModFileName]) -> Result<(), StorageError> {
        (**self).remove(instance, names)
    }

    fn clear_staging(&self, instance: &InstanceId) -> Result<(), StorageError> {
        (**self).clear_staging(instance)
    }
}
