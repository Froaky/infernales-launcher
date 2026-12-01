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
import type { InstanceDto } from './generated/InstanceDto';
import type { InstanceEntryDto } from './generated/InstanceEntryDto';
import type { InstanceFolderDto } from './generated/InstanceFolderDto';
import type { InstanceLimitsDto } from './generated/InstanceLimitsDto';
import type { InstanceSettingsDto } from './generated/InstanceSettingsDto';
import type { LanguageDto } from './generated/LanguageDto';
import type { LoaderDto } from './generated/LoaderDto';
import type { LogLineDto } from './generated/LogLineDto';
import type { LogStreamDto } from './generated/LogStreamDto';
import type { NewInstanceDto } from './generated/NewInstanceDto';
import type { OperationFinishedEvent } from './generated/OperationFinishedEvent';
import type { OnGameStartDto } from './generated/OnGameStartDto';
import type { OperationId } from './generated/OperationId';
import type { OperationOutcomeDto } from './generated/OperationOutcomeDto';
import type { OperationProgressEvent } from './generated/OperationProgressEvent';
import type { SettingsDto } from './generated/SettingsDto';
import type { StageDto } from './generated/StageDto';
import type { UiError } from './generated/UiError';
import type { VersionDto } from './generated/VersionDto';
import type { VersionKindDto } from './generated/VersionKindDto';
import { tauriBackend } from './tauri-backend';

export type {
  AccountDto,
  DisplayDto,
  GameLogEvent,
  GameStateDto,
  GameStateEvent,
  InstanceDto,
  InstanceEntryDto,
  InstanceFolderDto,
  InstanceLimitsDto,
  InstanceSettingsDto,
  LanguageDto,
  LoaderDto,
  LogLineDto,
  LogStreamDto,
  NewInstanceDto,
  OnGameStartDto,
  OperationFinishedEvent,
  OperationId,
  OperationOutcomeDto,
  OperationProgressEvent,
  SettingsDto,
  StageDto,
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
