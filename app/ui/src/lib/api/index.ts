/**
 * The only module the rest of the UI imports to talk to the Rust core.
 * Types come from `./generated` (created by ts-rs; never edited by hand).
 *
 * With `VITE_MOCK_API=1` in development (`npm run dev`), an in-memory simulation answers
 * instead of Tauri, so screens can be built in a plain browser. It never reaches a
 * production build.
 */
import { EVENTS, type Backend, type CommandName, type Commands, type Unlisten } from './contract';
import type { AccountDto } from './generated/AccountDto';
import type { GameLogEvent } from './generated/GameLogEvent';
import type { GameStateDto } from './generated/GameStateDto';
import type { DisplayDto } from './generated/DisplayDto';
import type { GameStateEvent } from './generated/GameStateEvent';
import type { HardwareDto } from './generated/HardwareDto';
import type { HardwareReportDto } from './generated/HardwareReportDto';
import type { InstanceDto } from './generated/InstanceDto';
import type { InstanceEntryDto } from './generated/InstanceEntryDto';
import type { InstanceFolderDto } from './generated/InstanceFolderDto';
import type { InstanceModsDto } from './generated/InstanceModsDto';
import type { InstanceLimitsDto } from './generated/InstanceLimitsDto';
import type { InstanceSettingsDto } from './generated/InstanceSettingsDto';
import type { LanguageDto } from './generated/LanguageDto';
import type { LoaderChoiceDto } from './generated/LoaderChoiceDto';
import type { LoaderDto } from './generated/LoaderDto';
import type { LoaderOptionDto } from './generated/LoaderOptionDto';
import type { InstalledModDto } from './generated/InstalledModDto';
import type { InstalledModEntryDto } from './generated/InstalledModEntryDto';
import type { ModBlockerDto } from './generated/ModBlockerDto';
import type { ModPlanEntryDto } from './generated/ModPlanEntryDto';
import type { ModProjectDto } from './generated/ModProjectDto';
import type { ModRefDto } from './generated/ModRefDto';
import type { ModSkippedDto } from './generated/ModSkippedDto';
import type { ModSortDto } from './generated/ModSortDto';
import type { ReportedModDto } from './generated/ReportedModDto';
import type { LogLineDto } from './generated/LogLineDto';
import type { LogStreamDto } from './generated/LogStreamDto';
import type { ModDetailDto } from './generated/ModDetailDto';
import type { ModInstallReportDto } from './generated/ModInstallReportDto';
import type { ModPlanDto } from './generated/ModPlanDto';
import type { ModRemovalDto } from './generated/ModRemovalDto';
import type { ModRemovalPlanDto } from './generated/ModRemovalPlanDto';
import type { ModSearchResultsDto } from './generated/ModSearchResultsDto';
import type { ModSelectionDto } from './generated/ModSelectionDto';
import type { ModQueryDto } from './generated/ModQueryDto';
import type { NewInstanceDto } from './generated/NewInstanceDto';
import type { OperationFinishedEvent } from './generated/OperationFinishedEvent';
import type { OnGameStartDto } from './generated/OnGameStartDto';
import type { OperationId } from './generated/OperationId';
import type { OperationOutcomeDto } from './generated/OperationOutcomeDto';
import type { OperationProgressEvent } from './generated/OperationProgressEvent';
import type { RecipeDto } from './generated/RecipeDto';
import type { SettingsDto } from './generated/SettingsDto';
import type { StageDto } from './generated/StageDto';
import type { DiskKindDto } from './generated/DiskKindDto';
import type { GraphicsDto } from './generated/GraphicsDto';
import type { ParticlesDto } from './generated/ParticlesDto';
import type { PcTierDto } from './generated/PcTierDto';
import type { ReasonDto } from './generated/ReasonDto';
import type { RecommendationDto } from './generated/RecommendationDto';
import type { ScreenDto } from './generated/ScreenDto';
import type { SettingDto } from './generated/SettingDto';
import type { SettingValueDto } from './generated/SettingValueDto';
import type { TierFactorDto } from './generated/TierFactorDto';
import type { TierSubjectDto } from './generated/TierSubjectDto';
import type { TuningAppliedDto } from './generated/TuningAppliedDto';
import type { TuningBackupDto } from './generated/TuningBackupDto';
import type { TuningReportDto } from './generated/TuningReportDto';
import type { UiError } from './generated/UiError';
import type { VersionDto } from './generated/VersionDto';
import type { VersionKindDto } from './generated/VersionKindDto';
import { tauriBackend } from './tauri-backend';

export type {
  AccountDto,
  DiskKindDto,
  DisplayDto,
  GameLogEvent,
  GameStateDto,
  GameStateEvent,
  GraphicsDto,
  HardwareDto,
  HardwareReportDto,
  InstanceDto,
  InstanceEntryDto,
  InstanceFolderDto,
  InstanceLimitsDto,
  InstanceModsDto,
  InstanceSettingsDto,
  LanguageDto,
  InstalledModDto,
  InstalledModEntryDto,
  LoaderChoiceDto,
  LoaderDto,
  LoaderOptionDto,
  LogLineDto,
  LogStreamDto,
  ModBlockerDto,
  ModDetailDto,
  ModInstallReportDto,
  ModPlanDto,
  ModPlanEntryDto,
  ModProjectDto,
  ModRefDto,
  ModRemovalDto,
  ModRemovalPlanDto,
  ModSearchResultsDto,
  ModSelectionDto,
  ModSkippedDto,
  ModSortDto,
  ModQueryDto,
  NewInstanceDto,
  OnGameStartDto,
  OperationFinishedEvent,
  OperationId,
  OperationOutcomeDto,
  OperationProgressEvent,
  ParticlesDto,
  PcTierDto,
  ReasonDto,
  RecipeDto,
  RecommendationDto,
  ReportedModDto,
  ScreenDto,
  SettingDto,
  SettingsDto,
  SettingValueDto,
  StageDto,
  TierFactorDto,
  TierSubjectDto,
  TuningAppliedDto,
  TuningBackupDto,
  TuningReportDto,
  UiError,
  Unlisten,
  VersionDto,
  VersionKindDto,
};

/** A failed command. `code` is a translation key and `params` fill its placeholders. */
export class ApiError extends Error {
  readonly code: string;
  readonly params: Readonly<Record<string, string>>;

  constructor(code: string, params: Readonly<Record<string, string>> = {}) {
    super(code);
    this.code = code;
    this.params = params;
  }
}

const UNKNOWN_ERROR_CODE = 'app.unknown_error';

// `import.meta.env.DEV` is the literal `false` in a production build, so the bundler drops
// the simulation and its chunk entirely.
const backend: Promise<Backend> =
  import.meta.env.DEV && import.meta.env.VITE_MOCK_API === '1'
    ? import('./mock/mock-backend').then((module) => module.createMockBackend())
    : Promise.resolve(tauriBackend);

function isUiError(value: unknown): value is UiError {
  return (
    typeof value === 'object' &&
    value !== null &&
    'code' in value &&
    typeof value.code === 'string' &&
    'params' in value
  );
}

function toApiError(failure: unknown): ApiError {
  return isUiError(failure)
    ? new ApiError(failure.code, failure.params)
    : new ApiError(UNKNOWN_ERROR_CODE);
}

async function call<C extends CommandName>(
  command: C,
  args: Commands[C]['args'],
): Promise<Commands[C]['result']> {
  try {
    return await (await backend).invoke(command, args);
  } catch (failure) {
    throw toApiError(failure);
  }
}

const NO_ARGS: Record<string, never> = {};

/**
 * Lists the installable Minecraft versions, newest first.
 * @param kinds Release channels to include; only stable releases when omitted.
 * @throws {ApiError} When the version catalog cannot be read.
 */
export async function listVersions(kinds?: readonly VersionKindDto[]): Promise<VersionDto[]> {
  return call('list_versions', { kinds: kinds ?? null });
}

/**
 * The limits of the instance form: default and accepted memory, longest name.
 * @throws {ApiError} Never in practice; kept for a uniform API.
 */
export async function getInstanceLimits(): Promise<InstanceLimitsDto> {
  return call('instance_limits', NO_ARGS);
}

/**
 * Lists every instance: last played first, then newest first. A damaged instance comes as
 * `{ status: 'broken', id, error }` so it can still be deleted.
 * @throws {ApiError} When the data folder cannot be read (`storage.failed`).
 */
export async function listInstances(): Promise<InstanceEntryDto[]> {
  return call('list_instances', NO_ARGS);
}

/**
 * The mod loaders that support a Minecraft version, each with its recommended build; empty
 * when none does. It asks the loader service: call it when the player picks mods, never in
 * the background.
 * @throws {ApiError} `loader.unreachable`, `loader.invalid_data`, `version.invalid_id`.
 */
export async function listLoaders(version: string): Promise<LoaderOptionDto[]> {
  return call('list_loaders', { version });
}

/**
 * Creates an instance. Nothing is downloaded until it is installed or played.
 * @throws {ApiError} `instance.name_*`, `instance.invalid_memory`, `version.invalid_id`,
 * `storage.failed`.
 */
export async function createInstance(request: NewInstanceDto): Promise<InstanceDto> {
  return call('create_instance', { request });
}

/**
 * Deletes an instance **with its worlds**. The UI must ask the player first; the literal
 * `true` makes that explicit at every call site.
 * @throws {ApiError} `instance.not_found`, `operation.already_running`,
 * `game.already_running`, `instance.confirmation_required`, `storage.failed`.
 */
export async function deleteInstance(
  instanceId: string,
  confirmation: { readonly confirmDeletingWorlds: true },
): Promise<void> {
  await call('delete_instance', {
    instance_id: instanceId,
    confirm_deleting_worlds: confirmation.confirmDeletingWorlds,
  });
}

/**
 * Replaces the memory, the extra JVM arguments and the window of an instance. They apply the
 * next time the game starts. Fails with `operation.already_running` or `game.already_running`
 * while the instance installs or plays, and with `instance.memory_above_computer` when the
 * computer cannot give that much memory (see `InstanceLimitsDto.max_memory_mb`).
 */
export async function updateInstanceSettings(
  instanceId: string,
  settings: InstanceSettingsDto,
): Promise<InstanceDto> {
  return call('update_instance_settings', { instance_id: instanceId, settings });
}

/** Renames an instance. The name is only a label, so it does not have to be unique. */
export async function renameInstance(instanceId: string, name: string): Promise<InstanceDto> {
  return call('rename_instance', { instance_id: instanceId, name });
}

/**
 * Copies an instance with its worlds under a new identifier and the name `name`. It can take a
 * while with big worlds. Fails while the source installs or plays.
 */
export async function duplicateInstance(instanceId: string, name: string): Promise<InstanceDto> {
  return call('duplicate_instance', { instance_id: instanceId, name });
}

/** Shows the game folder or the logs of an instance in the file manager of the system. */
export async function openInstanceFolder(
  instanceId: string,
  kind: InstanceFolderDto,
): Promise<void> {
  await call('open_instance_folder', { instance_id: instanceId, kind });
}

/**
 * Checks the hash of every file of an instance and downloads again what is damaged. Worlds
 * and options are not touched. Reports like `installInstance`.
 */
export async function repairInstance(instanceId: string): Promise<OperationId> {
  return call('repair_instance', { instance_id: instanceId });
}

/** The settings of the launcher: the saved ones, or the defaults before any was saved. */
export async function getSettings(): Promise<SettingsDto> {
  return call('get_settings', NO_ARGS);
}

/** Saves the settings of the launcher and returns them. Both choices are always sent. */
export async function updateSettings(settings: SettingsDto): Promise<SettingsDto> {
  return call('update_settings', { settings });
}

/**
 * The chosen offline account, or `null` before the player picks a name.
 * @throws {ApiError} `account.corrupt`, `account.unsupported_schema`, `storage.failed`.
 */
export async function getAccount(): Promise<AccountDto | null> {
  return call('get_account', NO_ARGS);
}

/**
 * Chooses the offline account `name` (3 to 16 letters, digits or `_`) and remembers it.
 * @throws {ApiError} `account.name_length`, `account.name_invalid_character`,
 * `storage.failed`.
 */
export async function setAccount(name: string): Promise<AccountDto> {
  return call('set_account', { name });
}

/**
 * Starts installing everything the instance needs (version, Java, natives). Returns at once
 * with the operation id; follow it with {@link onOperationProgress} and
 * {@link onOperationFinished}.
 * @throws {ApiError} `instance.not_found`, `instance.corrupt`, `operation.already_running`,
 * `game.already_running`.
 */
export async function installInstance(instanceId: string): Promise<OperationId> {
  return call('install_instance', { instance_id: instanceId });
}

/**
 * Installs what is missing and starts the game. Returns at once with the operation id. The
 * operation finishes `completed` when the game process has started; from then on the game
 * is followed with {@link onGameState} and {@link onGameLog}. Without a chosen account the
 * operation still starts, and finishes `failed` with `account.missing` before any stage.
 * @throws {ApiError} `instance.not_found`, `instance.corrupt`, `operation.already_running`,
 * `game.already_running`.
 */
export async function playInstance(instanceId: string): Promise<OperationId> {
  return call('play_instance', { instance_id: instanceId });
}

/**
 * Asks a running operation to stop. It then finishes with outcome `cancelled`.
 * @throws {ApiError} `operation.not_found` when it already finished.
 */
export async function cancelOperation(operationId: OperationId): Promise<void> {
  await call('cancel_operation', { operation_id: operationId });
}

/**
 * Ends the game of an instance now. A `game-state` event with `exited` follows.
 * @throws {ApiError} `game.not_running`.
 */
export async function stopGame(instanceId: string): Promise<void> {
  await call('stop_game', { instance_id: instanceId });
}

/**
 * The last lines (up to 5000) the game of an instance wrote, oldest first. Empty when it
 * never ran in this session.
 */
export async function getGameLog(instanceId: string): Promise<LogLineDto[]> {
  return call('get_game_log', { instance_id: instanceId });
}

/**
 * One page of the mods that work with the Minecraft version and loader of the instance, with
 * which of them are installed. It asks Modrinth: call it when the player searches, never in
 * the background.
 * @throws {ApiError} `mods.instance_without_loader`, `mods.source_unreachable`,
 * `mods.source_busy`, `instance.not_found`.
 */
export async function searchMods(
  instanceId: string,
  query: ModQueryDto,
): Promise<ModSearchResultsDto> {
  return call('search_mods', { instance_id: instanceId, query });
}

/**
 * A mod, the version that would be installed in the instance (`null` when it has none) and
 * what is installed of it.
 * @throws {ApiError} `mods.unknown_project`, `mods.instance_without_loader`.
 */
export async function getMod(instanceId: string, projectId: string): Promise<ModDetailDto> {
  return call('get_mod', { instance_id: instanceId, project_id: projectId });
}

/**
 * The icon of a mod as a `data:` URL, ready for an `<img src>`.
 * @throws {ApiError} `mods.no_icon` or `mods.icon_unavailable`: show a placeholder.
 */
export async function getModIcon(projectId: string): Promise<string> {
  return call('get_mod_icon', { project_id: projectId });
}

/** The recipes ("run smoother", "shaders"...), in the order they are shown. Asks nothing. */
export async function listRecipes(): Promise<RecipeDto[]> {
  return call('list_recipes', NO_ARGS);
}

/**
 * What installing some projects or a recipe would do: the mods with their dependencies and
 * why, and the ones left out with the reason. Nothing is installed without the player seeing
 * this first.
 * @throws {ApiError} `mods.unknown_recipe`, `mods.instance_without_loader`,
 * `mods.too_many_requested`, `mods.source_*`.
 */
export async function planModInstall(
  instanceId: string,
  selection: ModSelectionDto,
): Promise<ModPlanDto> {
  return call('plan_mod_install', { instance_id: instanceId, selection });
}

/** What updating installed mods would do; `null` project ids mean all of them. */
export async function planModUpdates(
  instanceId: string,
  projectIds: readonly string[] | null,
): Promise<ModPlanDto> {
  return call('plan_mod_updates', {
    instance_id: instanceId,
    project_ids: projectIds === null ? null : [...projectIds],
  });
}

/**
 * Installs projects or a recipe. Only names are sent: the core resolves versions, files and
 * hashes again. Returns at once with the operation id; `operation-finished` carries the
 * report in `mods`.
 * @throws {ApiError} `operation.already_running`, `game.already_running`,
 * `instance.not_found`.
 */
export async function installMods(
  instanceId: string,
  selection: ModSelectionDto,
): Promise<OperationId> {
  return call('install_mods', { instance_id: instanceId, selection });
}

/** Updates installed mods (`null`: all of them). Reports like {@link installMods}. */
export async function updateMods(
  instanceId: string,
  projectIds: readonly string[] | null,
): Promise<OperationId> {
  return call('update_mods', {
    instance_id: instanceId,
    project_ids: projectIds === null ? null : [...projectIds],
  });
}

/** The mods Infernales installed in an instance, and the jars the player put there. */
export async function listInstanceMods(instanceId: string): Promise<InstanceModsDto> {
  return call('list_instance_mods', { instance_id: instanceId });
}

/** Who still needs the mods to remove, and which dependencies would be left over. */
export async function planModRemoval(
  instanceId: string,
  projectIds: readonly string[],
): Promise<ModRemovalPlanDto> {
  return call('plan_mod_removal', { instance_id: instanceId, project_ids: [...projectIds] });
}

/**
 * Removes mods Infernales installed; `removeOrphans` also removes the dependencies nobody
 * needs any more.
 * @throws {ApiError} `mods.removal_blocked` while others still need them,
 * `mods.nothing_to_remove`, `operation.already_running`, `game.already_running`.
 */
export async function removeMods(
  instanceId: string,
  projectIds: readonly string[],
  removeOrphans: boolean,
): Promise<ModRemovalDto> {
  return call('remove_mods', {
    instance_id: instanceId,
    project_ids: [...projectIds],
    remove_orphans: removeOrphans,
  });
}

/** Reads the computer (once per run of the app, in a worker thread). Never fails. */
export async function detectHardware(): Promise<HardwareReportDto> {
  return call('detect_hardware', NO_ARGS);
}

/**
 * Saves the corrections of the player, replacing every earlier one; an empty `HardwareDto`
 * clears them all.
 * @throws {ApiError} `hardware.invalid_*`, `hardware.too_many_adapters`, `hardware.corrupt`,
 * `hardware.unsupported_schema`, `storage.failed`.
 */
export async function correctHardware(correction: HardwareDto): Promise<HardwareReportDto> {
  return call('correct_hardware', { correction });
}

/**
 * The class of the PC and the recommended configuration of one instance. Changes nothing.
 * @throws {ApiError} `instance.not_found`, `instance.corrupt`, `tuning.options_unreadable`.
 */
export async function recommendTuning(instanceId: string): Promise<TuningReportDto> {
  return call('recommend_tuning', { instance_id: instanceId });
}

/**
 * Applies only the ticked rows to one instance, after saving a copy. Mods are never installed:
 * `mod_recipe` comes back for the mods plan and its confirmation.
 * @throws {ApiError} `operation.already_running`, `game.already_running`,
 * `tuning.options_unreadable`, `instance.not_found`, `storage.failed`.
 */
export async function applyTuning(instanceId: string, settings: readonly SettingDto[]): Promise<TuningAppliedDto> {
  return call('apply_tuning', { instance_id: instanceId, settings: [...settings] });
}

/**
 * Goes back to the most recent copy, exactly, and consumes it.
 * @throws {ApiError} `tuning.nothing_to_undo`, `tuning.backup_missing`,
 * `operation.already_running`, `game.already_running`, `storage.failed`.
 */
export async function undoTuning(instanceId: string): Promise<TuningBackupDto> {
  return call('undo_tuning', { instance_id: instanceId });
}

/** Progress of install and play operations: about ten per second, plus one per stage. */
export async function onOperationProgress(
  handler: (event: OperationProgressEvent) => void,
): Promise<Unlisten> {
  return (await backend).listen(EVENTS.operationProgress, handler);
}

/** The last event of every operation: completed, cancelled or failed with its error. */
export async function onOperationFinished(
  handler: (event: OperationFinishedEvent) => void,
): Promise<Unlisten> {
  return (await backend).listen(EVENTS.operationFinished, handler);
}

/** Changes of a game's state: starting, running, exited with its code. */
export async function onGameState(handler: (event: GameStateEvent) => void): Promise<Unlisten> {
  return (await backend).listen(EVENTS.gameState, handler);
}

/** New game output in batches (every 100 ms or 200 lines). */
export async function onGameLog(handler: (event: GameLogEvent) => void): Promise<Unlisten> {
  return (await backend).listen(EVENTS.gameLog, handler);
}

/**
 * The version of the installed app, as `tauri.conf.json` declares it. It is read locally:
 * there is no network request.
 * @throws {ApiError} Never in practice; kept for a uniform API.
 */
export async function getAppVersion(): Promise<string> {
  try {
    return await (await backend).appVersion();
  } catch (failure) {
    throw toApiError(failure);
  }
}
