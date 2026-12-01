//! Codes of the errors about the hardware and the recommended configuration.

use launcher_app::ports::{GameOptionsError, HardwareCorrectionError, TuningBackupError};
use launcher_app::usecases::{CorrectHardwareError, TuningError};
use launcher_domain::hardware::{
    InvalidHardware, MAX_CPU_THREADS, MAX_GPU_NAMES, MAX_NAME_LENGTH, MAX_SCREEN_SIDE,
    MEMORY_RANGE_MB,
};

use super::UiError;

impl From<InvalidHardware> for UiError {
    fn from(error: InvalidHardware) -> Self {
        match error {
            InvalidHardware::Name => Self::with(
                "hardware.invalid_name",
                &[("max", MAX_NAME_LENGTH.to_string())],
            ),
            InvalidHardware::TooManyAdapters => Self::with(
                "hardware.too_many_adapters",
                &[("max", MAX_GPU_NAMES.to_string())],
            ),
            InvalidHardware::Cores => Self::with(
                "hardware.invalid_cores",
                &[("max", MAX_CPU_THREADS.to_string())],
            ),
            InvalidHardware::Memory => Self::with(
                "hardware.invalid_memory",
                &[
                    ("min", MEMORY_RANGE_MB.start().to_string()),
                    ("max", MEMORY_RANGE_MB.end().to_string()),
                ],
            ),
            InvalidHardware::Screen => Self::with(
                "hardware.invalid_screen",
                &[("max", MAX_SCREEN_SIDE.to_string())],
            ),
        }
    }
}

impl From<HardwareCorrectionError> for UiError {
    fn from(error: HardwareCorrectionError) -> Self {
        match error {
            HardwareCorrectionError::Corrupt => Self::plain("hardware.corrupt"),
            HardwareCorrectionError::UnsupportedSchema { version } => Self::with(
                "hardware.unsupported_schema",
                &[("version", version.to_string())],
            ),
            HardwareCorrectionError::Storage => Self::plain("storage.failed"),
        }
    }
}

impl From<CorrectHardwareError> for UiError {
    fn from(error: CorrectHardwareError) -> Self {
        match error {
            CorrectHardwareError::Invalid(invalid) => invalid.into(),
            CorrectHardwareError::Store(store) => store.into(),
        }
    }
}

impl From<GameOptionsError> for UiError {
    fn from(error: GameOptionsError) -> Self {
        match error {
            GameOptionsError::Unreadable => Self::plain("tuning.options_unreadable"),
            GameOptionsError::Storage => Self::plain("storage.failed"),
        }
    }
}

impl From<TuningBackupError> for UiError {
    fn from(error: TuningBackupError) -> Self {
        match error {
            TuningBackupError::NotFound => Self::plain("tuning.backup_missing"),
            TuningBackupError::Storage => Self::plain("storage.failed"),
        }
    }
}

impl From<TuningError> for UiError {
    fn from(error: TuningError) -> Self {
        match error {
            TuningError::Busy(busy) => busy.into(),
            TuningError::Instance(store) => store.into(),
            TuningError::Options(options) => options.into(),
            TuningError::Backup(backup) => backup.into(),
            // The rules only produce valid values: if one is not, it is a bug, not a user error.
            TuningError::Value(_) => Self::plain("app.unknown_error"),
            TuningError::NothingToUndo => Self::plain("tuning.nothing_to_undo"),
        }
    }
}
