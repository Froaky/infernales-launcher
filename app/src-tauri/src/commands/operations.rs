//! Commands that start, cancel and follow long operations and games.

use crate::dto::{LogLineDto, OperationId};
use crate::error::UiError;

use super::not_wired;

/// Starts installing what the instance needs. Returns at once; progress arrives as events.
#[tauri::command(rename_all = "snake_case")]
pub async fn install_instance(instance_id: String) -> Result<OperationId, UiError> {
    not_wired(instance_id)
}

/// Starts installing what is missing and then the game. Returns at once.
#[tauri::command(rename_all = "snake_case")]
pub async fn play_instance(instance_id: String) -> Result<OperationId, UiError> {
    not_wired(instance_id)
}

/// Asks a running operation to stop. It ends with `operation-finished` and `cancelled`.
#[tauri::command(rename_all = "snake_case")]
pub async fn cancel_operation(operation_id: String) -> Result<(), UiError> {
    not_wired(operation_id)
}

/// Ends the game of an instance. It ends with `game-state` and `exited`.
#[tauri::command(rename_all = "snake_case")]
pub async fn stop_game(instance_id: String) -> Result<(), UiError> {
    not_wired(instance_id)
}

/// The last lines (up to 5000) the game of an instance wrote, oldest first.
#[tauri::command(rename_all = "snake_case")]
pub async fn get_game_log(instance_id: String) -> Result<Vec<LogLineDto>, UiError> {
    not_wired(instance_id)
}
