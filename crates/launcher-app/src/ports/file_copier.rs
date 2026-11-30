//! Port: copying a file inside the data folder.

use launcher_domain::relative_path::RelativePath;

use super::StorageError;

/// Copies files inside the data folder, for the assets that legacy versions look up by name.
pub trait FileCopier: Sync {
    /// Copies `from` to `to`, creating the folders of `to` and replacing what is there.
    ///
    /// # Errors
    /// Returns [`StorageError`] when `from` cannot be read or `to` cannot be written.
    fn copy(&self, from: &RelativePath, to: &RelativePath) -> Result<(), StorageError>;
}

impl<C: FileCopier + ?Sized> FileCopier for &C {
    fn copy(&self, from: &RelativePath, to: &RelativePath) -> Result<(), StorageError> {
        (**self).copy(from, to)
    }
}
