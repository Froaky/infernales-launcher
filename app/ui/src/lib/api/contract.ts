/**
 * The contract with the Rust core: every command with its arguments and result, and every
 * event with its payload. Shapes come from `./generated` (ts-rs); this file only ties each
 * command and event name to them. It must match `app/src-tauri/src/commands*` and the README
 * of `src-tauri`.
 */
import type { AccountDto } from './generated/AccountDto';
import type { EventName } from './generated/EventName';
import type { InstanceFolderDto } from './generated/InstanceFolderDto';
import type { InstanceModsDto } from './generated/InstanceModsDto';
import type { ModDetailDto } from './generated/ModDetailDto';
import type { ModPlanDto } from './generated/ModPlanDto';
import type { ModRemovalDto } from './generated/ModRemovalDto';
import type { ModRemovalPlanDto } from './generated/ModRemovalPlanDto';
import type { ModSearchResultsDto } from './generated/ModSearchResultsDto';
import type { ModSelectionDto } from './generated/ModSelectionDto';
import type { ModQueryDto } from './generated/ModQueryDto';
import type { RecipeDto } from './generated/RecipeDto';
import type { InstanceSettingsDto } from './generated/InstanceSettingsDto';
import type { SettingsDto } from './generated/SettingsDto';
import type { HardwareDto } from './generated/HardwareDto';
import type { HardwareReportDto } from './generated/HardwareReportDto';
import type { GameLogEvent } from './generated/GameLogEvent';
import type { GameStateEvent } from './generated/GameStateEvent';
import type { InstanceDto } from './generated/InstanceDto';
import type { InstanceEntryDto } from './generated/InstanceEntryDto';
import type { InstanceLimitsDto } from './generated/InstanceLimitsDto';
import type { LoaderOptionDto } from './generated/LoaderOptionDto';
import type { LogLineDto } from './generated/LogLineDto';
import type { NewInstanceDto } from './generated/NewInstanceDto';
import type { OperationFinishedEvent } from './generated/OperationFinishedEvent';
import type { OperationId } from './generated/OperationId';
import type { OperationProgressEvent } from './generated/OperationProgressEvent';
import type { SettingDto } from './generated/SettingDto';
import type { TuningAppliedDto } from './generated/TuningAppliedDto';
import type { TuningBackupDto } from './generated/TuningBackupDto';
import type { TuningReportDto } from './generated/TuningReportDto';
import type { VersionDto } from './generated/VersionDto';
import type { VersionKindDto } from './generated/VersionKindDto';

/** Arguments and result of every command, keyed by the command name Tauri registers. */
export interface Commands {
  list_versions: { args: { kinds: readonly VersionKindDto[] | null }; result: VersionDto[] };
  instance_limits: { args: Record<string, never>; result: InstanceLimitsDto };
  list_instances: { args: Record<string, never>; result: InstanceEntryDto[] };
  /** The mod loaders that support a Minecraft version; asks the loader service once. */
  list_loaders: { args: { version: string }; result: LoaderOptionDto[] };
  /** With a mod loader it asks the loader service once; see the README of `src-tauri`. */
  create_instance: { args: { request: NewInstanceDto }; result: InstanceDto };
  delete_instance: {
    args: { instance_id: string; confirm_deleting_worlds: boolean };
    result: null;
  };
  update_instance_settings: {
    args: { instance_id: string; settings: InstanceSettingsDto };
    result: InstanceDto;
  };
  rename_instance: { args: { instance_id: string; name: string }; result: InstanceDto };
  duplicate_instance: { args: { instance_id: string; name: string }; result: InstanceDto };
  open_instance_folder: {
    args: { instance_id: string; kind: InstanceFolderDto };
    result: null;
  };
  get_settings: { args: Record<string, never>; result: SettingsDto };
  update_settings: { args: { settings: SettingsDto }; result: SettingsDto };
  get_account: { args: Record<string, never>; result: AccountDto | null };
  set_account: { args: { name: string }; result: AccountDto };
  install_instance: { args: { instance_id: string }; result: OperationId };
  repair_instance: { args: { instance_id: string }; result: OperationId };
  play_instance: { args: { instance_id: string }; result: OperationId };
  cancel_operation: { args: { operation_id: OperationId }; result: null };
  stop_game: { args: { instance_id: string }; result: null };
  get_game_log: { args: { instance_id: string }; result: LogLineDto[] };
  /** One page of the mods that work with the instance. Asks Modrinth; only when called. */
  search_mods: {
    args: { instance_id: string; query: ModQueryDto };
    result: ModSearchResultsDto;
  };
  get_mod: { args: { instance_id: string; project_id: string }; result: ModDetailDto };
  /** The icon as a `data:` URL; fails when it has none (the UI shows a placeholder). */
  get_mod_icon: { args: { project_id: string }; result: string };
  list_recipes: { args: Record<string, never>; result: RecipeDto[] };
  /** What installing projects or a recipe would do. Changes nothing. */
  plan_mod_install: {
    args: { instance_id: string; selection: ModSelectionDto };
    result: ModPlanDto;
  };
  /** What updating would do; `project_ids: null` means every installed mod. */
  plan_mod_updates: {
    args: { instance_id: string; project_ids: string[] | null };
    result: ModPlanDto;
  };
  /** An operation: its result arrives in `operation-finished` (`mods` has the report). */
  install_mods: {
    args: { instance_id: string; selection: ModSelectionDto };
    result: OperationId;
  };
  update_mods: {
    args: { instance_id: string; project_ids: string[] | null };
    result: OperationId;
  };
  list_instance_mods: { args: { instance_id: string }; result: InstanceModsDto };
  plan_mod_removal: {
    args: { instance_id: string; project_ids: string[] };
    result: ModRemovalPlanDto;
  };
  remove_mods: {
    args: { instance_id: string; project_ids: string[]; remove_orphans: boolean };
    result: ModRemovalDto;
  };
  /** Reads the computer, once per run of the app; never fails (what cannot be read is `null`). */
  detect_hardware: { args: Record<string, never>; result: HardwareReportDto };
  /** Replaces every correction of the player; an empty `HardwareDto` clears them. */
  correct_hardware: { args: { correction: HardwareDto }; result: HardwareReportDto };
  /** The class of the PC and one row per setting for the instance. Changes nothing. */
  recommend_tuning: { args: { instance_id: string }; result: TuningReportDto };
  /** Applies only the named rows, after taking a copy; mods are never installed here. */
  apply_tuning: {
    args: { instance_id: string; settings: SettingDto[] };
    result: TuningAppliedDto;
  };
  /** Restores the most recent copy exactly and consumes it. */
  undo_tuning: { args: { instance_id: string }; result: TuningBackupDto };
}

/** A command name. */
export type CommandName = keyof Commands;

/** The event names, checked against the ones Rust emits (`EventName`). */
export const EVENTS = {
  operationProgress: 'infernales://operation-progress',
  operationFinished: 'infernales://operation-finished',
  gameState: 'infernales://game-state',
  gameLog: 'infernales://game-log',
} as const satisfies Record<string, EventName>;

/** The payload of every event, keyed by its name. */
export interface EventPayloads {
  'infernales://operation-progress': OperationProgressEvent;
  'infernales://operation-finished': OperationFinishedEvent;
  'infernales://game-state': GameStateEvent;
  'infernales://game-log': GameLogEvent;
}

/** Stops listening to an event. */
export type Unlisten = () => void;

/**
 * Something that runs commands and delivers events: the Tauri core, or the in-memory
 * simulation used to build screens in a plain browser.
 */
export interface Backend {
  /** Runs `command`. Rejects with a `UiError` when the core reports one. */
  invoke<C extends CommandName>(command: C, args: Commands[C]['args']): Promise<Commands[C]['result']>;
  /** Calls `handler` with the payload of every `event` until the returned function is called. */
  listen<E extends EventName>(event: E, handler: (payload: EventPayloads[E]) => void): Promise<Unlisten>;
  /** The version of the installed app (the one in `tauri.conf.json`). */
  appVersion(): Promise<string>;
}
