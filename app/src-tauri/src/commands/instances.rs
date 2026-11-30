//! Commands about instances: limits, list, create and delete.

use crate::dto::{InstanceDto, InstanceEntryDto, InstanceLimitsDto, NewInstanceDto};
use crate::error::UiError;

use super::not_wired;

/// The limits of the instance form: default and accepted memory, longest name.
#[tauri::command(rename_all = "snake_case")]
pub fn instance_limits() -> Result<InstanceLimitsDto, UiError> {
    not_wired(())
}

/// Every instance, last played first, then newest first. Damaged ones are listed as `broken`.
#[tauri::command(rename_all = "snake_case")]
pub async fn list_instances() -> Result<Vec<InstanceEntryDto>, UiError> {
    not_wired(())
}

/// Creates an instance. Nothing is downloaded until it is installed or played.
#[tauri::command(rename_all = "snake_case")]
pub async fn create_instance(request: NewInstanceDto) -> Result<InstanceDto, UiError> {
    not_wired(request)
}

/// Deletes an instance with its worlds. `confirm_deleting_worlds` must be `true`.
#[tauri::command(rename_all = "snake_case")]
pub async fn delete_instance(
    instance_id: String,
    confirm_deleting_worlds: bool,
) -> Result<(), UiError> {
    not_wired((instance_id, confirm_deleting_worlds))
}
