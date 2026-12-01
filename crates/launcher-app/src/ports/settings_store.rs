//! Port: where the settings of the launcher are kept.

use launcher_domain::settings::LauncherSettings;

/// Keeps the settings of the launcher (`settings.json` on disk).
pub trait SettingsStore: Sync {
    /// The saved settings, or `None` before the player changes any.
    ///
    /// # Errors
    /// Returns the reason the stored settings cannot be read.
    fn load(&self) -> Result<Option<LauncherSettings>, SettingsStoreError>;

    /// Remembers `settings`. Writing is atomic. A damaged file is replaced; a file from a newer
    /// launcher is never overwritten.
    ///
    /// # Errors
    /// Returns [`SettingsStoreError::UnsupportedSchema`] when the file is from a newer
    /// launcher, or [`SettingsStoreError::Storage`] when it cannot be written.
    fn save(&self, settings: &LauncherSettings) -> Result<(), SettingsStoreError>;
}

impl<S: SettingsStore + ?Sized> SettingsStore for &S {
    fn load(&self) -> Result<Option<LauncherSettings>, SettingsStoreError> {
        (**self).load()
    }

    fn save(&self, settings: &LauncherSettings) -> Result<(), SettingsStoreError> {
        (**self).save(settings)
    }
}

/// Why the stored settings cannot be read or written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum SettingsStoreError {
    /// The file is damaged or does not follow the format.
    #[error("the settings file is damaged")]
    Corrupt,
    /// The file was written by a newer launcher.
    #[error("the settings file uses the newer format {version}")]
    UnsupportedSchema {
        /// The format version found.
        version: u32,
    },
    /// The data folder cannot be read or written.
    #[error("the data folder could not be read or written")]
    Storage,
}
