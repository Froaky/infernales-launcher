//! Commands about mods. Thin: parse the identifiers the interface sent, call a use case and
//! convert the result. The interface sends only names (instances, projects, recipes), never an
//! address or a hash; the core resolves everything from the mod source again.

use launcher_app::usecases::{ModRequest, SearchQuery};
use launcher_domain::instance::InstanceId;
use launcher_domain::mods::{OrphanPolicy, ProjectId};
use tauri::{AppHandle, State};

use crate::dto::{
    InstanceModsDto, ModDetailDto, ModPlanDto, ModQueryDto, ModRemovalDto, ModRemovalPlanDto,
    ModSearchResultsDto, ModSelectionDto, OperationId, RecipeDto, project_ids, update_request,
};
use crate::error::UiError;
use crate::operations::{ModsOperation, run_mods};
use crate::state::AppState;

/// One page of the mods that work with an instance.
// Tauri hands managed state over by value, so the lint cannot be satisfied here.
#[allow(clippy::needless_pass_by_value)]
#[tauri::command(rename_all = "snake_case")]
pub async fn search_mods(
    state: State<'_, AppState>,
    instance_id: String,
    query: ModQueryDto,
) -> Result<ModSearchResultsDto, UiError> {
    let instance = InstanceId::parse(&instance_id)?;
    let query = SearchQuery {
        text: &query.text,
        order: query.order.into(),
        offset: query.offset,
        limit: query.limit,
    };
    let results = state.search_mods().execute(&instance, query).await?;
    Ok(results.into())
}

/// The details of a mod, and the version that would be installed in the instance.
#[allow(clippy::needless_pass_by_value)]
#[tauri::command(rename_all = "snake_case")]
pub async fn get_mod(
    state: State<'_, AppState>,
    instance_id: String,
    project_id: String,
) -> Result<ModDetailDto, UiError> {
    let instance = InstanceId::parse(&instance_id)?;
    let project = ProjectId::parse(&project_id)?;
    Ok(state.get_mod().execute(&instance, &project).await?.into())
}

/// The icon of a mod as a `data:` URL. Fails when it has none or it cannot be provided: the
/// interface then shows a placeholder.
#[allow(clippy::needless_pass_by_value)]
#[tauri::command(rename_all = "snake_case")]
pub async fn get_mod_icon(
    state: State<'_, AppState>,
    project_id: String,
) -> Result<String, UiError> {
    let project = ProjectId::parse(&project_id)?;
    Ok(state.mod_icon().execute(&project).await?)
}

/// The recipes, in the order they are shown. Nothing is asked of the network.
#[allow(clippy::needless_pass_by_value)]
#[tauri::command(rename_all = "snake_case")]
pub async fn list_recipes(state: State<'_, AppState>) -> Result<Vec<RecipeDto>, UiError> {
    Ok(state
        .recipes_catalog()
        .iter()
        .map(RecipeDto::from)
        .collect())
}

/// What installing some projects or a recipe would do. Changes nothing.
#[allow(clippy::needless_pass_by_value)]
#[tauri::command(rename_all = "snake_case")]
pub async fn plan_mod_install(
    state: State<'_, AppState>,
    instance_id: String,
    selection: ModSelectionDto,
) -> Result<ModPlanDto, UiError> {
    plan(&state, &instance_id, selection.into_request()?).await
}

/// What updating installed mods would do (`null` project identifiers: all of them).
#[allow(clippy::needless_pass_by_value)]
#[tauri::command(rename_all = "snake_case")]
pub async fn plan_mod_updates(
    state: State<'_, AppState>,
    instance_id: String,
    project_ids: Option<Vec<String>>,
) -> Result<ModPlanDto, UiError> {
    plan(&state, &instance_id, update_request(project_ids)?).await
}

async fn plan(
    state: &AppState,
    instance_id: &str,
    request: ModRequest,
) -> Result<ModPlanDto, UiError> {
    let instance = InstanceId::parse(instance_id)?;
    let cancel = launcher_app::cancellation::CancellationToken::new();
    let plan = state
        .mods_planner()
        .execute(&instance, &request, &cancel)
        .await?;
    Ok(ModPlanDto::from(&plan))
}

/// Installs projects or a recipe. Returns at once; follow it with the operation events.
#[allow(clippy::needless_pass_by_value)]
#[tauri::command(rename_all = "snake_case")]
pub async fn install_mods(
    app: AppHandle,
    state: State<'_, AppState>,
    instance_id: String,
    selection: ModSelectionDto,
) -> Result<OperationId, UiError> {
    start(app, &state, &instance_id, selection.into_request()?)
}

/// Updates installed mods (`null` project identifiers: all of them). Returns at once.
#[allow(clippy::needless_pass_by_value)]
#[tauri::command(rename_all = "snake_case")]
pub async fn update_mods(
    app: AppHandle,
    state: State<'_, AppState>,
    instance_id: String,
    project_ids: Option<Vec<String>>,
) -> Result<OperationId, UiError> {
    start(app, &state, &instance_id, update_request(project_ids)?)
}

fn start(
    app: AppHandle,
    state: &AppState,
    instance_id: &str,
    request: ModRequest,
) -> Result<OperationId, UiError> {
    let instance = InstanceId::parse(instance_id)?;
    state.instances_get(&instance)?;
    let lease = state
        .activity
        .start_operation(&instance)
        .map_err(|busy| UiError::from(busy).and("instance_id", instance_id.to_owned()))?;
    let id = OperationId(lease.id().to_string());
    let operation = ModsOperation {
        app,
        lease,
        instance,
        request,
    };
    tauri::async_runtime::spawn(run_mods(operation));
    Ok(id)
}

/// The mods of an instance: what Infernales installed and the player's own jars.
#[allow(clippy::needless_pass_by_value)]
#[tauri::command(rename_all = "snake_case")]
pub async fn list_instance_mods(
    state: State<'_, AppState>,
    instance_id: String,
) -> Result<InstanceModsDto, UiError> {
    let instance = InstanceId::parse(&instance_id)?;
    Ok(state.list_mods().execute(&instance)?.into())
}

/// Who still needs the mods to remove, and which dependencies would be left over.
#[allow(clippy::needless_pass_by_value)]
#[tauri::command(rename_all = "snake_case")]
pub async fn plan_mod_removal(
    state: State<'_, AppState>,
    instance_id: String,
    project_ids: Vec<String>,
) -> Result<ModRemovalPlanDto, UiError> {
    let instance = InstanceId::parse(&instance_id)?;
    let preview = state
        .plan_removal()
        .execute(&instance, &self::project_ids(&project_ids)?)?;
    Ok(ModRemovalPlanDto::from(&preview))
}

/// Removes mods Infernales installed; with `remove_orphans`, also the dependencies nobody
/// needs any more. Fails while others still need them, naming nothing the player has not seen
/// in the plan.
#[allow(clippy::needless_pass_by_value)]
#[tauri::command(rename_all = "snake_case")]
pub async fn remove_mods(
    state: State<'_, AppState>,
    instance_id: String,
    project_ids: Vec<String>,
    remove_orphans: bool,
) -> Result<ModRemovalDto, UiError> {
    let instance = InstanceId::parse(&instance_id)?;
    let orphans = if remove_orphans {
        OrphanPolicy::Remove
    } else {
        OrphanPolicy::Keep
    };
    let report = state
        .remove_mods()
        .execute(&instance, &self::project_ids(&project_ids)?, orphans)
        .map_err(|error| UiError::from(error).and("instance_id", instance_id))?;
    Ok(ModRemovalDto {
        removed: report.removed.iter().map(ToString::to_string).collect(),
    })
}
