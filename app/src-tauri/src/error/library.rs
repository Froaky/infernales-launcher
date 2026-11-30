//! Codes of the errors about instances, the account, operations and games.

use launcher_app::activity::{Busy, UnknownOperation};
use launcher_app::ports::{AccountStoreError, InstanceStoreError, StorageError};
use launcher_app::usecases::{ConfirmationRequired, DeleteInstanceError};
use launcher_domain::account::{PlayerName, PlayerNameError};
use launcher_domain::instance::{InstanceNameError, InvalidInstanceId};
use launcher_domain::launch::{Memory, MemoryError};
use launcher_domain::version::VersionIdError;

use super::UiError;

impl From<InstanceStoreError> for UiError {
    fn from(error: InstanceStoreError) -> Self {
        match error {
            InstanceStoreError::NotFound => Self::plain("instance.not_found"),
            InstanceStoreError::Corrupt => Self::plain("instance.corrupt"),
            InstanceStoreError::UnsupportedSchema { version } => Self::with(
                "instance.unsupported_schema",
                &[("version", version.to_string())],
            ),
            InstanceStoreError::Storage => Self::plain("storage.failed"),
        }
    }
}

impl From<AccountStoreError> for UiError {
    fn from(error: AccountStoreError) -> Self {
        match error {
            AccountStoreError::Corrupt => Self::plain("account.corrupt"),
            AccountStoreError::UnsupportedSchema { version } => Self::with(
                "account.unsupported_schema",
                &[("version", version.to_string())],
            ),
            AccountStoreError::Storage => Self::plain("storage.failed"),
        }
    }
}

impl From<StorageError> for UiError {
    fn from(_: StorageError) -> Self {
        Self::plain("storage.failed")
    }
}

impl From<InstanceNameError> for UiError {
    fn from(error: InstanceNameError) -> Self {
        match error {
            InstanceNameError::Empty => Self::plain("instance.name_empty"),
            InstanceNameError::TooLong { max } => {
                Self::with("instance.name_too_long", &[("max", max.to_string())])
            }
            InstanceNameError::InvalidCharacter { character } => Self::with(
                "instance.name_invalid_character",
                &[("character", character.to_string())],
            ),
            InstanceNameError::Reserved => Self::plain("instance.name_reserved"),
        }
    }
}

impl From<MemoryError> for UiError {
    fn from(_: MemoryError) -> Self {
        Self::with(
            "instance.invalid_memory",
            &[
                ("min", Memory::LOWEST_MAXIMUM_MB.to_string()),
                ("max", Memory::HIGHEST_MAXIMUM_MB.to_string()),
            ],
        )
    }
}

impl From<VersionIdError> for UiError {
    fn from(error: VersionIdError) -> Self {
        match error {
            VersionIdError::Empty | VersionIdError::SurroundingWhitespace => {
                Self::plain("version.invalid_id")
            }
        }
    }
}

/// An identifier that is not one of an instance names no instance.
impl From<InvalidInstanceId> for UiError {
    fn from(_: InvalidInstanceId) -> Self {
        Self::plain("instance.not_found")
    }
}

impl From<PlayerNameError> for UiError {
    fn from(error: PlayerNameError) -> Self {
        match error {
            PlayerNameError::InvalidLength { .. } => Self::with(
                "account.name_length",
                &[
                    ("min", PlayerName::MIN_LEN.to_string()),
                    ("max", PlayerName::MAX_LEN.to_string()),
                ],
            ),
            PlayerNameError::InvalidCharacter { character } => Self::with(
                "account.name_invalid_character",
                &[("character", character.to_string())],
            ),
        }
    }
}

impl From<ConfirmationRequired> for UiError {
    fn from(_: ConfirmationRequired) -> Self {
        Self::plain("instance.confirmation_required")
    }
}

impl From<UnknownOperation> for UiError {
    fn from(_: UnknownOperation) -> Self {
        Self::plain("operation.not_found")
    }
}

/// A busy instance; the caller adds which one with [`UiError::and`].
impl From<Busy> for UiError {
    fn from(error: Busy) -> Self {
        match error {
            Busy::OperationRunning => Self::plain("operation.already_running"),
            Busy::GameRunning => Self::plain("game.already_running"),
        }
    }
}

impl From<DeleteInstanceError> for UiError {
    fn from(error: DeleteInstanceError) -> Self {
        match error {
            DeleteInstanceError::Busy(busy) => busy.into(),
            DeleteInstanceError::Store(store) => store.into(),
        }
    }
}
