//! Commands that start, cancel and follow long operations and games.

use std::future::Future;
use std::sync::Arc;

use launcher_app::activity::OperationId as CoreOperationId;
use launcher_app::ports::InstanceRepository;
use launcher_domain::instance::InstanceId;
use tauri::{AppHandle, State};

use crate::dto::{LogLineDto, OperationId};
use crate::error::UiError;
use crate::operations::{Operation, run_install, run_play, run_repair};
use crate::state::AppState;

/// Prefix of the text form of an operation id (`op-7`).
const OPERATION_PREFIX: &str = "op-";

/// Starts installing what the instance needs. Returns at once; progress arrives as events.
// Tauri hands managed state over by value, so the lint cannot be satisfied here.
#[allow(clippy::needless_pass_by_value)]
#[tauri::command(rename_all = "snake_case")]
pub async fn install_instance(
    app: AppHandle,
    state: State<'_, AppState>,
    instance_id: String,
) -> Result<OperationId, UiError> {
    start(app, &state, &instance_id, run_install)
}

/// Starts installing what is missing and then the game. Returns at once.
#[allow(clippy::needless_pass_by_value)]
#[tauri::command(rename_all = "snake_case")]
pub async fn play_instance(
    app: AppHandle,
    state: State<'_, AppState>,
    instance_id: String,
) -> Result<OperationId, UiError> {
    start(app, &state, &instance_id, run_play)
}

/// Reserves the instance and runs `work` on it in the background.
/// Checks the hash of every file of the instance and downloads again what is damaged. It
/// reports like [`install_instance`] and never touches the worlds.
#[allow(clippy::needless_pass_by_value)]
#[tauri::command(rename_all = "snake_case")]
pub async fn repair_instance(
    app: AppHandle,
    state: State<'_, AppState>,
    instance_id: String,
) -> Result<OperationId, UiError> {
    start(app, &state, &instance_id, run_repair)
}

fn start<F>(
    app: AppHandle,
    state: &AppState,
    instance_id: &str,
    work: fn(Operation) -> F,
) -> Result<OperationId, UiError>
where
    F: Future<Output = ()> + Send + 'static,
{
    let instance = InstanceId::parse(instance_id)?;
    state.instances.get(&instance)?;
    let lease = state
        .activity
        .start_operation(&instance)
        .map_err(|busy| UiError::from(busy).and("instance_id", instance_id.to_owned()))?;
    let id = OperationId(lease.id().to_string());
    let operation = Operation {
        app,
        play: Arc::clone(&state.play),
        lease,
        instance,
    };
    tauri::async_runtime::spawn(work(operation));
    Ok(id)
}

/// Asks a running operation to stop. It ends with `operation-finished` and `cancelled`.
#[allow(clippy::needless_pass_by_value)]
#[tauri::command(rename_all = "snake_case")]
pub async fn cancel_operation(
    state: State<'_, AppState>,
    operation_id: String,
) -> Result<(), UiError> {
    let value = operation_id
        .strip_prefix(OPERATION_PREFIX)
        .and_then(|number| number.parse().ok())
        .ok_or_else(|| UiError::plain("operation.not_found"))?;
    Ok(state.activity.cancel(CoreOperationId::from_value(value))?)
}

/// Ends the game of an instance. It ends with `game-state` and `exited`.
#[allow(clippy::needless_pass_by_value)]
#[tauri::command(rename_all = "snake_case")]
pub async fn stop_game(state: State<'_, AppState>, instance_id: String) -> Result<(), UiError> {
    let instance = InstanceId::parse(&instance_id)?;
    let control = state
        .games
        .control(&instance)
        .ok_or_else(|| UiError::plain("game.not_running"))?;
    control.stop.notify_one();
    Ok(())
}

/// The last lines (up to 5000) the game of an instance wrote, oldest first.
#[allow(clippy::needless_pass_by_value)]
#[tauri::command(rename_all = "snake_case")]
pub async fn get_game_log(
    state: State<'_, AppState>,
    instance_id: String,
) -> Result<Vec<LogLineDto>, UiError> {
    let instance = InstanceId::parse(&instance_id)?;
    let lines = state
        .games
        .log(&instance)
        .map(|log| log.lines())
        .unwrap_or_default();
    Ok(lines.into_iter().map(LogLineDto::from).collect())
}
