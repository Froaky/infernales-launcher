//! Port: what is already in the data folder.

use std::future::Future;

use launcher_domain::integrity::Sha1Hex;
use launcher_domain::relative_path::RelativePath;

/// Reads the files of the data folder, to decide what still has to be downloaded.
pub trait InstalledFiles: Sync {
    /// The size of the file at `path`, or `None` when there is no file there.
    ///
    /// # Errors
    /// Returns [`StorageError`] when the data folder cannot be read.
    fn size_of(
        &self,
        path: &RelativePath,
    ) -> impl Future<Output = Result<Option<u64>, StorageError>> + Send;

    /// The SHA-1 of the file at `path`, or `None` when there is no file there.
    ///
    /// The file is read in a stream, never whole into memory.
    ///
    /// # Errors
    /// Returns [`StorageError`] when the data folder cannot be read.
    fn sha1_of(
        &self,
        path: &RelativePath,
    ) -> impl Future<Output = Result<Option<Sha1Hex>, StorageError>> + Send;
}

impl<F: InstalledFiles + ?Sized> InstalledFiles for &F {
    fn size_of(
        &self,
        path: &RelativePath,
    ) -> impl Future<Output = Result<Option<u64>, StorageError>> + Send {
        (**self).size_of(path)
    }

    fn sha1_of(
        &self,
        path: &RelativePath,
    ) -> impl Future<Output = Result<Option<Sha1Hex>, StorageError>> + Send {
        (**self).sha1_of(path)
    }
}

/// The data folder could not be read or written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("the data folder could not be read or written")]
pub struct StorageError;
