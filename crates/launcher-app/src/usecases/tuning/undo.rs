//! Use case: undo the last configuration change of an instance.

use launcher_domain::instance::InstanceId;

use super::TuningError;
use crate::activity::InstanceActivity;
use crate::ports::{TuningBackup, TuningBackups};

/// Puts back the files as they were before the last change. Each undo uses up one copy, so
/// undoing twice goes back two changes.
pub struct UndoTuning<B> {
    backups: B,
    activity: InstanceActivity,
}

impl<B: TuningBackups> UndoTuning<B> {
    /// The use case over `backups`, checking `activity` first.
    #[must_use]
    pub fn new(backups: B, activity: InstanceActivity) -> Self {
        Self { backups, activity }
    }

    /// Restores `options.txt` and `instance.json` of `id` from the latest copy and returns it.
    ///
    /// # Errors
    /// Returns [`TuningError::Busy`] while the instance installs or plays,
    /// [`TuningError::NothingToUndo`] when there is no copy, or the reason the files cannot be
    /// restored (the copy is then kept).
    pub fn execute(&self, id: &InstanceId) -> Result<TuningBackup, TuningError> {
        let _lease = self.activity.start_maintenance(id)?;
        let backup = self.backups.latest(id)?.ok_or(TuningError::NothingToUndo)?;
        self.backups.restore(id, &backup)?;
        self.backups.discard(id, &backup)?;
        Ok(backup)
    }
}
