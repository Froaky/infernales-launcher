//! Port: the parts of a Java runtime that are not downloaded files.

use launcher_domain::java_runtime::RuntimeLink;
use launcher_domain::relative_path::RelativePath;

use super::StorageError;

/// Creates the folders, permissions and links a runtime manifest asks for, in the data folder.
///
/// Every operation is idempotent: doing it again leaves the same result.
pub trait RuntimeFiles: Sync {
    /// Creates the folder `path` and its parents.
    ///
    /// # Errors
    /// Returns [`StorageError`] when the folder cannot be created.
    fn create_directory(&self, path: &RelativePath) -> Result<(), StorageError>;

    /// Lets the file at `path` be run. Systems without that permission ignore it.
    ///
    /// # Errors
    /// Returns [`StorageError`] when the permission cannot be changed.
    fn mark_executable(&self, path: &RelativePath) -> Result<(), StorageError>;

    /// Makes `link.path` lead to `link.resolved`, replacing what is there. Systems where
    /// links need special rights may copy the file instead.
    ///
    /// # Errors
    /// Returns [`StorageError`] when the link cannot be created.
    fn create_link(&self, link: &RuntimeLink) -> Result<(), StorageError>;
}

impl<R: RuntimeFiles + ?Sized> RuntimeFiles for &R {
    fn create_directory(&self, path: &RelativePath) -> Result<(), StorageError> {
        (**self).create_directory(path)
    }

    fn mark_executable(&self, path: &RelativePath) -> Result<(), StorageError> {
        (**self).mark_executable(path)
    }

    fn create_link(&self, link: &RuntimeLink) -> Result<(), StorageError> {
        (**self).create_link(link)
    }
}
