//! Commands about instances: limits, list, create and delete.

use launcher_app::usecases::{
    CreateInstance, DeleteConfirmation, DeleteInstance, GetMemoryAdvice, ListInstances,
    NewInstance, ResolveLoader,
};
use launcher_domain::instance::{InstanceId, InstanceName};
use launcher_domain::version::VersionId;
use launcher_infra::time::SystemWallClock;
use tauri::State;

use crate::dto::{
    InstanceDto, InstanceEntryDto, InstanceLimitsDto, LoaderOptionDto, NewInstanceDto,
};
use crate::error::UiError;
use crate::state::AppState;

/// The limits of the instance form: default and accepted memory, longest name.
#[allow(clippy::needless_pass_by_value)]
#[tauri::command(rename_all = "snake_case")]
pub async fn instance_limits(state: State<'_, AppState>) -> Result<InstanceLimitsDto, UiError> {
    Ok(InstanceLimitsDto::for_advice(
        GetMemoryAdvice::new(&state.memory).execute(),
    ))
}

/// Every instance, last played first, then newest first. Damaged ones are listed as `broken`.
// Tauri hands managed state over by value, so the lint cannot be satisfied here.
#[allow(clippy::needless_pass_by_value)]
#[tauri::command(rename_all = "snake_case")]
pub async fn list_instances(state: State<'_, AppState>) -> Result<Vec<InstanceEntryDto>, UiError> {
    let entries = ListInstances::new(&state.instances).execute()?;
    Ok(entries.into_iter().map(InstanceEntryDto::from).collect())
}

/// Creates an instance. Nothing is downloaded until it is installed or played; with a mod
/// loader, the service of the loader is asked once for its newest stable build.
#[allow(clippy::needless_pass_by_value)]
#[tauri::command(rename_all = "snake_case")]
pub async fn create_instance(
    state: State<'_, AppState>,
    request: NewInstanceDto,
) -> Result<InstanceDto, UiError> {
    let advice = GetMemoryAdvice::new(&state.memory).execute();
    let name = InstanceName::parse(&request.name)?;
    let version = VersionId::parse(request.version.trim())?;
    let memory = advice.choose(request.memory_mb)?;
    let loader = ResolveLoader::new(&state.loaders)
        .execute(&version, request.loader.into())
        .await?;
    let new = NewInstance {
        name,
        version,
        loader,
        memory,
    };
    let create = CreateInstance::new(&state.instances, &state.ids, SystemWallClock);
    Ok(create.execute(new)?.into())
}

/// The mod loaders that support a Minecraft version, each with its recommended build. Empty
/// when none does. It asks the loader service once, when called.
#[allow(clippy::needless_pass_by_value)]
#[tauri::command(rename_all = "snake_case")]
pub async fn list_loaders(
    state: State<'_, AppState>,
    version: String,
) -> Result<Vec<LoaderOptionDto>, UiError> {
    let version = VersionId::parse(version.trim())?;
    let options = ResolveLoader::new(&state.loaders).options(&version).await?;
    Ok(options.into_iter().map(LoaderOptionDto::from).collect())
}

/// Deletes an instance with its worlds. `confirm_deleting_worlds` must be `true`.
#[allow(clippy::needless_pass_by_value)]
#[tauri::command(rename_all = "snake_case")]
pub async fn delete_instance(
    state: State<'_, AppState>,
    instance_id: String,
    confirm_deleting_worlds: bool,
) -> Result<(), UiError> {
    let confirmation = DeleteConfirmation::from_answer(confirm_deleting_worlds)?;
    let id = InstanceId::parse(&instance_id)?;
    let delete = DeleteInstance::new(&state.instances, state.activity.clone());
    delete
        .execute(&id, confirmation)
        .map_err(|error| UiError::from(error).and("instance_id", instance_id))
}
