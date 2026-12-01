//! Commands that change an instance: its settings and name, a copy of it, and showing its
//! folders.

use launcher_app::usecases::{
    DuplicateInstance, DuplicatePorts, OpenInstanceFolder, RenameInstance, UpdateInstanceSettings,
};
use launcher_domain::instance::{InstanceId, InstanceName, InstanceSettings};
use launcher_infra::time::SystemWallClock;
use tauri::{AppHandle, Manager, State};

use crate::dto::{InstanceDto, InstanceFolderDto, InstanceSettingsDto};
use crate::error::UiError;
use crate::state::AppState;

// Tauri hands managed state over by value, so the lint cannot be satisfied here.
#[allow(clippy::needless_pass_by_value)]
#[tauri::command(rename_all = "snake_case")]
pub async fn update_instance_settings(
    state: State<'_, AppState>,
    instance_id: String,
    settings: InstanceSettingsDto,
) -> Result<InstanceDto, UiError> {
    let id = InstanceId::parse(&instance_id)?;
    let settings = InstanceSettings::try_from(settings)?;
    let update =
        UpdateInstanceSettings::new(&state.instances, &state.memory, state.activity.clone());
    update
        .execute(&id, settings)
        .map(InstanceDto::from)
        .map_err(|error| UiError::from(error).and("instance_id", instance_id))
}

#[allow(clippy::needless_pass_by_value)]
#[tauri::command(rename_all = "snake_case")]
pub async fn rename_instance(
    state: State<'_, AppState>,
    instance_id: String,
    name: String,
) -> Result<InstanceDto, UiError> {
    let id = InstanceId::parse(&instance_id)?;
    let name = InstanceName::parse(&name)?;
    RenameInstance::new(&state.instances, state.activity.clone())
        .execute(&id, name)
        .map(InstanceDto::from)
        .map_err(|error| UiError::from(error).and("instance_id", instance_id))
}

/// Copies the instance with its worlds. The copy can take a while with big worlds, so it runs
/// on a thread meant for blocking work, not on the one that answers the other commands.
#[tauri::command(rename_all = "snake_case")]
pub async fn duplicate_instance(
    app: AppHandle,
    instance_id: String,
    name: String,
) -> Result<InstanceDto, UiError> {
    let source = InstanceId::parse(&instance_id)?;
    let name = InstanceName::parse(&name)?;
    let copied = tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        let ports = DuplicatePorts {
            repository: &state.instances,
            ids: &state.ids,
            clock: SystemWallClock,
            copier: &state.copier,
            mods: &state.mods_store,
        };
        DuplicateInstance::new(ports, state.activity.clone()).execute(&source, name)
    })
    .await
    .map_err(|_| UiError::plain("app.unknown_error"))?;
    copied
        .map(InstanceDto::from)
        .map_err(|error| UiError::from(error).and("instance_id", instance_id))
}

#[allow(clippy::needless_pass_by_value)]
#[tauri::command(rename_all = "snake_case")]
pub async fn open_instance_folder(
    state: State<'_, AppState>,
    instance_id: String,
    kind: InstanceFolderDto,
) -> Result<(), UiError> {
    let id = InstanceId::parse(&instance_id)?;
    Ok(OpenInstanceFolder::new(&state.instances, &state.opener).execute(&id, kind.into())?)
}
