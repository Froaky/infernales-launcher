//! Port: the `options.txt` of an instance.

use launcher_domain::instance::InstanceId;
use launcher_domain::tuning::{GameOptions, OptionChange};

/// Reads and writes the options of the game in `instances/<id>/game/options.txt`.
///
/// The file belongs to the game, which writes many more keys than tuning knows. An
/// implementation changes only the lines it is asked to and keeps every other line as it is.
pub trait GameOptionsStore: Sync {
    /// The values tuning cares about, or `None` while the game has not written the file yet.
    ///
    /// # Errors
    /// Returns [`GameOptionsError::Unreadable`] when the file exists but is not text, or
    /// [`GameOptionsError::Storage`] when it cannot be read.
    fn read(&self, instance: &InstanceId) -> Result<Option<GameOptions>, GameOptionsError>;

    /// Sets each of `changes`, adding the line when the file has none for that key and creating
    /// the file when it does not exist. Writing is atomic.
    ///
    /// # Errors
    /// Returns [`GameOptionsError::Unreadable`] when the file exists but is not text (it is
    /// left untouched), or [`GameOptionsError::Storage`] when it cannot be written.
    fn update(
        &self,
        instance: &InstanceId,
        changes: &[OptionChange],
    ) -> Result<(), GameOptionsError>;
}

impl<S: GameOptionsStore + ?Sized> GameOptionsStore for &S {
    fn read(&self, instance: &InstanceId) -> Result<Option<GameOptions>, GameOptionsError> {
        (**self).read(instance)
    }

    fn update(
        &self,
        instance: &InstanceId,
        changes: &[OptionChange],
    ) -> Result<(), GameOptionsError> {
        (**self).update(instance, changes)
    }
}

/// Why `options.txt` cannot be read or written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum GameOptionsError {
    /// The file is not text the launcher can safely edit.
    #[error("the options file of the game is not readable text")]
    Unreadable,
    /// The file cannot be read or written.
    #[error("the options file could not be read or written")]
    Storage,
}
