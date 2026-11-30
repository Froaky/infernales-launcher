//! Port: where the chosen account is kept.

use launcher_domain::account::PlayerName;

/// Keeps the offline account the player chose (`accounts.json` on disk). Only the name is
/// kept: the UUID is derived from it and an offline account has no token.
pub trait AccountStore: Sync {
    /// The chosen player name, or `None` before one is chosen.
    ///
    /// # Errors
    /// Returns the reason the stored account cannot be read.
    fn load(&self) -> Result<Option<PlayerName>, AccountStoreError>;

    /// Remembers `name` as the chosen account. Writing is atomic. A damaged file is replaced;
    /// a file from a newer launcher is never overwritten.
    ///
    /// # Errors
    /// Returns [`AccountStoreError::UnsupportedSchema`] when the file is from a newer
    /// launcher, or [`AccountStoreError::Storage`] when it cannot be written.
    fn save(&self, name: &PlayerName) -> Result<(), AccountStoreError>;
}

impl<S: AccountStore + ?Sized> AccountStore for &S {
    fn load(&self) -> Result<Option<PlayerName>, AccountStoreError> {
        (**self).load()
    }

    fn save(&self, name: &PlayerName) -> Result<(), AccountStoreError> {
        (**self).save(name)
    }
}

/// Why the stored account cannot be read or written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum AccountStoreError {
    /// The file is damaged or does not follow the format.
    #[error("the account file is damaged")]
    Corrupt,
    /// The file was written by a newer launcher.
    #[error("the account file uses the newer format {version}")]
    UnsupportedSchema {
        /// The format version found.
        version: u32,
    },
    /// The data folder cannot be read or written.
    #[error("the data folder could not be read or written")]
    Storage,
}
