//! Why a tuning use case failed.

use launcher_domain::hardware::InvalidHardware;
use launcher_domain::tuning::TuningValueError;

use crate::activity::Busy;
use crate::ports::{
    GameOptionsError, HardwareCorrectionError, InstanceStoreError, TuningBackupError,
};

/// Why a correction of the hardware was not saved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum CorrectHardwareError {
    /// What the player typed is not acceptable.
    #[error(transparent)]
    Invalid(#[from] InvalidHardware),
    /// The corrections could not be written.
    #[error(transparent)]
    Store(#[from] HardwareCorrectionError),
}

/// Why a configuration was not recommended, applied or undone.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TuningError {
    /// The instance is installing, starting or playing.
    #[error(transparent)]
    Busy(#[from] Busy),
    /// The instance does not exist or cannot be read or written.
    #[error(transparent)]
    Instance(#[from] InstanceStoreError),
    /// `options.txt` cannot be read or written.
    #[error(transparent)]
    Options(#[from] GameOptionsError),
    /// The copy of the files cannot be made or restored.
    #[error(transparent)]
    Backup(#[from] TuningBackupError),
    /// A recommended value is not valid (the rules never produce one).
    #[error(transparent)]
    Value(#[from] TuningValueError),
    /// There is no copy to go back to.
    #[error("there is no configuration change to undo")]
    NothingToUndo,
}
