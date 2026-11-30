//! Port: where instances are kept.

use launcher_domain::instance::{Instance, InstanceId};

/// Keeps the description of every instance (`instances/<id>/instance.json` on disk).
///
/// Writing is atomic: a crash never leaves a half-written description. A damaged or newer
/// description is never overwritten or removed, except by [`InstanceRepository::delete`].
pub trait InstanceRepository: Sync {
    /// Every instance, readable or not, in no particular order. Folders that are not named
    /// with an [`InstanceId`] are ignored.
    ///
    /// # Errors
    /// Returns [`InstanceStoreError::Storage`] when the instances folder cannot be read.
    fn list(&self) -> Result<Vec<InstanceEntry>, InstanceStoreError>;

    /// The instance `id`.
    ///
    /// # Errors
    /// Returns [`InstanceStoreError::NotFound`] when it does not exist, or the reason it
    /// cannot be read.
    fn get(&self, id: &InstanceId) -> Result<Instance, InstanceStoreError>;

    /// Creates or replaces the description of `instance`.
    ///
    /// # Errors
    /// Returns [`InstanceStoreError::Storage`] when it cannot be written.
    fn save(&self, instance: &Instance) -> Result<(), InstanceStoreError>;

    /// Removes the instance `id` with everything in its folder, its worlds included. Works on
    /// damaged instances too.
    ///
    /// # Errors
    /// Returns [`InstanceStoreError::NotFound`] when it does not exist, or
    /// [`InstanceStoreError::Storage`] when it cannot be removed.
    fn delete(&self, id: &InstanceId) -> Result<(), InstanceStoreError>;
}

impl<R: InstanceRepository + ?Sized> InstanceRepository for &R {
    fn list(&self) -> Result<Vec<InstanceEntry>, InstanceStoreError> {
        (**self).list()
    }

    fn get(&self, id: &InstanceId) -> Result<Instance, InstanceStoreError> {
        (**self).get(id)
    }

    fn save(&self, instance: &Instance) -> Result<(), InstanceStoreError> {
        (**self).save(instance)
    }

    fn delete(&self, id: &InstanceId) -> Result<(), InstanceStoreError> {
        (**self).delete(id)
    }
}

/// One instance found in the repository.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InstanceEntry {
    /// A readable instance.
    Readable(Instance),
    /// An instance folder whose description cannot be read.
    Broken {
        /// Its identifier (the folder name).
        id: InstanceId,
        /// Why it cannot be read.
        problem: InstanceStoreError,
    },
}

/// Why an instance cannot be read or written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum InstanceStoreError {
    /// There is no instance with that identifier.
    #[error("the instance does not exist")]
    NotFound,
    /// The description is missing, damaged or does not follow the format.
    #[error("the instance description is damaged")]
    Corrupt,
    /// The description was written by a newer launcher.
    #[error("the instance description uses the newer format {version}")]
    UnsupportedSchema {
        /// The format version found.
        version: u32,
    },
    /// The data folder cannot be read or written.
    #[error("the data folder could not be read or written")]
    Storage,
}
