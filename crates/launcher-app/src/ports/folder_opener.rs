//! Port: showing a folder of the data folder in the file manager of the system.

use launcher_domain::relative_path::RelativePath;

/// Opens a folder in the file manager (Explorer, Finder, the default manager of the desktop).
pub trait FolderOpener: Sync {
    /// Opens `folder`, a path inside the data folder, creating it first when it does not
    /// exist yet (an instance that was never played has no game folder, and showing an empty
    /// one is the answer the player expects). Nothing outside the data folder can be named: a
    /// [`RelativePath`] cannot leave it.
    ///
    /// # Errors
    /// Returns [`FolderOpenError`] when the folder cannot be created or the manager cannot be
    /// started.
    fn open(&self, folder: &RelativePath) -> Result<(), FolderOpenError>;
}

impl<O: FolderOpener + ?Sized> FolderOpener for &O {
    fn open(&self, folder: &RelativePath) -> Result<(), FolderOpenError> {
        (**self).open(folder)
    }
}

/// Why a folder was not opened.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum FolderOpenError {
    /// The folder does not exist and could not be created.
    #[error("the folder could not be created")]
    Storage,
    /// The file manager of the system could not be started.
    #[error("the file manager could not be started")]
    Unavailable,
}
