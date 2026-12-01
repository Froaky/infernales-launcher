//! Port: dated copies of `options.txt` and `instance.json` taken before tuning changes them.

use launcher_domain::instance::{InstanceId, Timestamp};

/// One copy, identified by the moment it was taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct TuningBackup {
    /// When it was taken. An implementation never gives two copies of one instance the same
    /// moment: it moves a later one forward by whole seconds.
    pub taken_at: Timestamp,
}

/// Keeps the copies of an instance. A copy is exact: restoring it gives back the files as they
/// were, byte for byte, and removes `options.txt` if the game had not written it yet.
pub trait TuningBackups: Sync {
    /// Copies `options.txt` (if it exists) and `instance.json` of `instance` as they are now.
    ///
    /// # Errors
    /// Returns [`TuningBackupError::Storage`] when the copy cannot be made, leaving no partial
    /// copy behind.
    fn create(
        &self,
        instance: &InstanceId,
        at: Timestamp,
    ) -> Result<TuningBackup, TuningBackupError>;

    /// The most recent copy, or `None` when there is none.
    ///
    /// # Errors
    /// Returns [`TuningBackupError::Storage`] when the copies cannot be listed.
    fn latest(&self, instance: &InstanceId) -> Result<Option<TuningBackup>, TuningBackupError>;

    /// Puts the files of `backup` back, replacing the current ones. The copy is kept.
    ///
    /// # Errors
    /// Returns [`TuningBackupError::NotFound`] when the copy does not exist (or is incomplete),
    /// or [`TuningBackupError::Storage`] when the files cannot be restored.
    fn restore(
        &self,
        instance: &InstanceId,
        backup: &TuningBackup,
    ) -> Result<(), TuningBackupError>;

    /// Deletes `backup`. Deleting one that does not exist is not an error.
    ///
    /// # Errors
    /// Returns [`TuningBackupError::Storage`] when it cannot be deleted.
    fn discard(
        &self,
        instance: &InstanceId,
        backup: &TuningBackup,
    ) -> Result<(), TuningBackupError>;
}

impl<S: TuningBackups + ?Sized> TuningBackups for &S {
    fn create(
        &self,
        instance: &InstanceId,
        at: Timestamp,
    ) -> Result<TuningBackup, TuningBackupError> {
        (**self).create(instance, at)
    }

    fn latest(&self, instance: &InstanceId) -> Result<Option<TuningBackup>, TuningBackupError> {
        (**self).latest(instance)
    }

    fn restore(
        &self,
        instance: &InstanceId,
        backup: &TuningBackup,
    ) -> Result<(), TuningBackupError> {
        (**self).restore(instance, backup)
    }

    fn discard(
        &self,
        instance: &InstanceId,
        backup: &TuningBackup,
    ) -> Result<(), TuningBackupError> {
        (**self).discard(instance, backup)
    }
}

/// Why a copy cannot be made, found or restored.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum TuningBackupError {
    /// There is no such copy, or it is incomplete.
    #[error("the backup does not exist")]
    NotFound,
    /// The files cannot be read or written.
    #[error("the backup could not be read or written")]
    Storage,
}
