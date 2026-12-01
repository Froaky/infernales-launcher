//! Port: where the log of each play of an instance is written.

use launcher_domain::instance::{InstanceId, Timestamp};

/// Creates the log file of a play. Files live in `instances/<id>/logs/` on disk.
pub trait GameLogStore: Sync {
    /// Creates a new empty log file for a play of `instance` that started at `started`, named
    /// with [`log_file_name`](launcher_domain::game_log_file::log_file_name), and removes the
    /// oldest log files so that only
    /// [`KEPT_LOG_FILES`](launcher_domain::game_log_file::KEPT_LOG_FILES) remain, the new one
    /// included. Only files named like the launcher's own are ever removed. Two plays that
    /// start in the same second get different files.
    ///
    /// # Errors
    /// Returns [`LogStoreError`] when the file cannot be created.
    fn create(
        &self,
        instance: &InstanceId,
        started: Timestamp,
    ) -> Result<Box<dyn LogWriter>, LogStoreError>;
}

impl<S: GameLogStore + ?Sized> GameLogStore for &S {
    fn create(
        &self,
        instance: &InstanceId,
        started: Timestamp,
    ) -> Result<Box<dyn LogWriter>, LogStoreError> {
        (**self).create(instance, started)
    }
}

/// An open log file. The implementation is chosen when the play starts, which is why this one
/// is used as a trait object.
pub trait LogWriter: Send {
    /// Appends `line` and a line break. The line is already free of secrets.
    ///
    /// # Errors
    /// Returns [`LogStoreError`] when it cannot be written.
    fn write_line(&mut self, line: &str) -> Result<(), LogStoreError>;
}

/// The log file cannot be created or written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("the log file could not be created or written")]
pub struct LogStoreError;
