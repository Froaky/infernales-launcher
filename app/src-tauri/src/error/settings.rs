//! Codes of the errors about instance settings, the launcher settings and opening folders.

use launcher_app::ports::{FolderOpenError, SettingsStoreError};
use launcher_app::usecases::{
    ChangeInstanceError, DuplicateInstanceError, OpenInstanceFolderError,
};
use launcher_domain::launch::{
    JvmArgumentsError, Memory, MemoryAdviceError, Resolution, ResolutionError,
};

use super::UiError;

impl From<MemoryAdviceError> for UiError {
    fn from(error: MemoryAdviceError) -> Self {
        match error {
            // The top of the range is what this computer allows, not the absolute cap.
            MemoryAdviceError::OutOfRange { highest_mb, .. } => Self::with(
                "instance.invalid_memory",
                &[
                    ("min", Memory::LOWEST_MAXIMUM_MB.to_string()),
                    ("max", highest_mb.to_string()),
                ],
            ),
            MemoryAdviceError::AboveComputer { highest_mb } => Self::with(
                "instance.memory_above_computer",
                &[("max", highest_mb.to_string())],
            ),
        }
    }
}

impl From<JvmArgumentsError> for UiError {
    fn from(error: JvmArgumentsError) -> Self {
        match error {
            JvmArgumentsError::Empty => Self::plain("instance.jvm_argument_empty"),
            JvmArgumentsError::TooLong { max } => Self::with(
                "instance.jvm_argument_too_long",
                &[("max", max.to_string())],
            ),
            JvmArgumentsError::ControlCharacter => {
                Self::plain("instance.jvm_argument_control_character")
            }
            JvmArgumentsError::MemoryFlag { argument } => {
                Self::with("instance.jvm_argument_memory", &[("argument", argument)])
            }
            JvmArgumentsError::TooMany { max } => Self::with(
                "instance.jvm_too_many_arguments",
                &[("max", max.to_string())],
            ),
        }
    }
}

impl From<ResolutionError> for UiError {
    fn from(_: ResolutionError) -> Self {
        Self::with(
            "instance.invalid_resolution",
            &[
                ("min", Resolution::LOWEST_SIDE.to_string()),
                ("max", Resolution::HIGHEST_SIDE.to_string()),
            ],
        )
    }
}

impl From<ChangeInstanceError> for UiError {
    fn from(error: ChangeInstanceError) -> Self {
        match error {
            ChangeInstanceError::Busy(busy) => busy.into(),
            ChangeInstanceError::Memory(memory) => memory.into(),
            ChangeInstanceError::Store(store) => store.into(),
        }
    }
}

impl From<DuplicateInstanceError> for UiError {
    fn from(error: DuplicateInstanceError) -> Self {
        match error {
            DuplicateInstanceError::Busy(busy) => busy.into(),
            DuplicateInstanceError::Store(store) => store.into(),
            DuplicateInstanceError::Mods(mods) => mods.into(),
        }
    }
}

impl From<FolderOpenError> for UiError {
    fn from(error: FolderOpenError) -> Self {
        match error {
            FolderOpenError::Storage => Self::plain("storage.failed"),
            FolderOpenError::Unavailable => Self::plain("folder.unavailable"),
        }
    }
}

impl From<OpenInstanceFolderError> for UiError {
    fn from(error: OpenInstanceFolderError) -> Self {
        match error {
            OpenInstanceFolderError::NotFound => Self::plain("instance.not_found"),
            OpenInstanceFolderError::Storage | OpenInstanceFolderError::UnsafeName(_) => {
                Self::plain("storage.failed")
            }
            OpenInstanceFolderError::Open(open) => open.into(),
        }
    }
}

impl From<SettingsStoreError> for UiError {
    fn from(error: SettingsStoreError) -> Self {
        match error {
            SettingsStoreError::Corrupt => Self::plain("settings.corrupt"),
            SettingsStoreError::UnsupportedSchema { version } => Self::with(
                "settings.unsupported_schema",
                &[("version", version.to_string())],
            ),
            SettingsStoreError::Storage => Self::plain("storage.failed"),
        }
    }
}
