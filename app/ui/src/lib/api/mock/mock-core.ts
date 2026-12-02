/**
 * The rules of the simulated core: instances, account, operations and games in memory.
 * Development only; never in a production build.
 */
import type { CommandName, Commands } from '../contract';
import type { AccountDto } from '../generated/AccountDto';
import type { InstanceDto } from '../generated/InstanceDto';
import type { InstanceEntryDto } from '../generated/InstanceEntryDto';
import type { InstanceSettingsDto } from '../generated/InstanceSettingsDto';
import type { NewInstanceDto } from '../generated/NewInstanceDto';
import type { SettingsDto } from '../generated/SettingsDto';
import type { MockEvents, MockFailures } from './mock-backend';
import { BROKEN_INSTANCE_ID, initialInstances, MOCK_LIMITS, MOCK_VERSIONS } from './mock-data';
import { mockLoaderOptions, uiError as error, validateDisplay, validateJvmArguments, validateMemory, validateName } from './mock-rules';
import { MockMods } from './mock-mods';
import { MockTuning } from './mock-tuning';
import { MockGames, MockOperations } from './mock-runs';

type Handlers = {
  [C in CommandName]: (args: Commands[C]['args']) => Commands[C]['result'];
};

const PLAYER_NAME = /^[A-Za-z0-9_]{3,16}$/;
/** The loader build the simulator "picks" for an instance with a mod loader. */
const MOCK_LOADER_VERSION = '0.20.1';
const LONG_COMMANDS: ReadonlySet<CommandName> = new Set([
  'install_instance',
  'repair_instance',
  'play_instance',
  'install_mods',
  'update_mods',
]);

/** Answers every command of the contract from memory. */
export class MockCore {
  private readonly instances = new Map<string, InstanceDto>();
  private readonly broken = new Set<string>([BROKEN_INSTANCE_ID]);
  private readonly installed = new Set<string>();
  private account: AccountDto | null = null;
  private settings: SettingsDto = { language: 'es', on_game_start: 'keep_open' };
  private readonly games: MockGames;
  private readonly operations: MockOperations;
  private readonly handlers: Handlers;
  private readonly mods: MockMods;
  private readonly tuning: MockTuning;

  constructor(
    events: MockEvents,
    private readonly failures: MockFailures,
  ) {
    for (const instance of initialInstances()) this.instances.set(instance.id, instance);
    this.games = new MockGames(events);
    this.operations = new MockOperations(events);
    this.mods = new MockMods({
      instance: (id) => this.get(id),
      ensureIdle: (id) => this.ensureIdle(id),
      operations: this.operations,
      takeFailure: () => this.failures.take('install_mods'),
    });
    this.tuning = new MockTuning({ instance: (id) => this.get(id), ensureIdle: (id) => this.ensureIdle(id) });
    this.mods.seed('5c0ffee5deadbeef');
    this.handlers = {
      list_versions: ({ kinds }) =>
        MOCK_VERSIONS.filter((version) => (kinds ?? ['release']).includes(version.kind)),
      instance_limits: () => MOCK_LIMITS,
      list_loaders: ({ version }) => mockLoaderOptions(version),
      list_instances: () => this.list(),
      create_instance: ({ request }) => this.create(request),
      delete_instance: (args) => this.delete(args.instance_id, args.confirm_deleting_worlds),
      update_instance_settings: ({ instance_id, settings }) => this.updateSettings(instance_id, settings),
      rename_instance: ({ instance_id, name }) => this.rename(instance_id, name),
      duplicate_instance: ({ instance_id, name }) => this.duplicate(instance_id, name),
      open_instance_folder: ({ instance_id }) => this.openFolder(instance_id),
      get_settings: () => this.settings,
      update_settings: ({ settings }) => (this.settings = settings),
      get_account: () => this.account,
      set_account: ({ name }) => this.setAccount(name),
      install_instance: ({ instance_id }) => this.start(instance_id, 'install'),
      repair_instance: ({ instance_id }) => this.start(instance_id, 'repair'),
      play_instance: ({ instance_id }) => this.start(instance_id, 'play'),
      cancel_operation: ({ operation_id }) => this.operations.cancel(operation_id),
      stop_game: ({ instance_id }) => this.games.stop(instance_id),
      get_game_log: ({ instance_id }) => this.games.log(instance_id),
      ...this.mods.handlers(),
      ...this.tuning.handlers(),
      // Installing and updating mods are operations with their own stages and report.
      install_mods: ({ instance_id, selection }) => this.mods.startInstall(instance_id, selection),
      update_mods: ({ instance_id, project_ids }) => this.mods.startUpdate(instance_id, project_ids),
    };
  }

  /** Runs `command`, throwing a `UiError` like the core would. */
  run<C extends CommandName>(command: C, args: Commands[C]['args']): Commands[C]['result'] {
    const failure = LONG_COMMANDS.has(command) ? undefined : this.failures.take(command);
    if (failure) throw failure;
    const handler: Handlers[C] = this.handlers[command];
    return handler(args);
  }

  private list(): InstanceEntryDto[] {
    const sorted = [...this.instances.values()].sort(
      (a, b) => (b.last_played ?? -1) - (a.last_played ?? -1) || b.created_at - a.created_at,
    );
    const ok: InstanceEntryDto[] = sorted.map((instance) => ({ status: 'ok', instance }));
    const broken: InstanceEntryDto[] = [...this.broken].map((id) => ({
      status: 'broken',
      id,
      error: error('instance.corrupt'),
    }));
    return [...ok, ...broken];
  }

  private create(request: NewInstanceDto): InstanceDto {
    const name = validateName(request.name);
    const memory = request.memory_mb ?? MOCK_LIMITS.recommended_memory_mb;
    validateMemory(memory);
    if (request.version.trim().length === 0) throw error('version.invalid_id');
    const hasLoader = request.loader !== 'vanilla';
    if (hasLoader && mockLoaderOptions(request.version).length === 0) {
      throw error('loader.unsupported_version', { game: request.version });
    }
    const instance: InstanceDto = {
      id: randomId(),
      name,
      version: request.version,
      loader: hasLoader ? 'fabric' : 'vanilla',
      loader_version: hasLoader ? MOCK_LOADER_VERSION : null,
      memory_mb: memory,
      jvm_arguments: [],
      display: { mode: 'game_default' },
      created_at: Math.floor(Date.now() / 1000),
      last_played: null,
    };
    this.instances.set(instance.id, instance);
    return instance;
  }

  private get(id: string): InstanceDto {
    const instance = this.instances.get(id);
    if (!instance) throw error(this.broken.has(id) ? 'instance.corrupt' : 'instance.not_found');
    return instance;
  }

  /** Replaces memory, arguments and window together, as the core does; refused while busy. */
  private updateSettings(id: string, settings: InstanceSettingsDto): InstanceDto {
    const instance = this.get(id);
    this.ensureIdle(id);
    validateMemory(settings.memory_mb);
    const jvmArguments = validateJvmArguments(settings.jvm_arguments);
    validateDisplay(settings.display);
    return Object.assign(instance, { memory_mb: settings.memory_mb, jvm_arguments: jvmArguments, display: settings.display });
  }

  private rename(id: string, name: string): InstanceDto {
    const instance = this.get(id);
    this.ensureIdle(id);
    instance.name = validateName(name);
    return instance;
  }

  private duplicate(id: string, name: string): InstanceDto {
    const source = this.get(id);
    this.ensureIdle(id);
    const copy = {
      ...source,
      jvm_arguments: [...source.jvm_arguments],
      id: randomId(),
      name: validateName(name),
      created_at: Math.floor(Date.now() / 1000),
      last_played: null,
    };
    this.instances.set(copy.id, copy);
    return copy;
  }

  private openFolder(id: string): null {
    if (!this.instances.has(id) && !this.broken.has(id)) throw error('instance.not_found');
    return null;
  }

  private delete(id: string, confirmed: boolean): null {
    if (!confirmed) throw error('instance.confirmation_required');
    if (!this.instances.has(id) && !this.broken.has(id)) throw error('instance.not_found');
    this.ensureIdle(id);
    this.instances.delete(id);
    this.broken.delete(id);
    this.installed.delete(id);
    this.mods.forget(id);
    this.tuning.forget(id);
    return null;
  }

  private setAccount(name: string): AccountDto {
    if (name.length < 3 || name.length > 16) {
      throw error('account.name_length', { min: '3', max: '16' });
    }
    if (!PLAYER_NAME.test(name)) {
      const character = [...name].find((letter) => !/[A-Za-z0-9_]/.test(letter)) ?? '';
      throw error('account.name_invalid_character', { character });
    }
    this.account = { name, uuid: fakeUuid(name) };
    return this.account;
  }

  private start(id: string, kind: 'install' | 'repair' | 'play'): string {
    if (this.broken.has(id)) throw error('instance.corrupt');
    const instance = this.instances.get(id);
    if (!instance) throw error('instance.not_found');
    this.ensureIdle(id);
    // As in the core, a missing account is not refused by the command: the operation starts
    // and fails at once, before any stage, with `account.missing`.
    const isAccountMissing = kind === 'play' && !this.account;
    const failure = isAccountMissing
      ? error('account.missing')
      : this.failures.take(kind === 'play' ? 'play_instance' : kind === 'repair' ? 'repair_instance' : 'install_instance');
    // A repair checks every file again, so it always shows the whole download.
    const isInstalled = isAccountMissing || (kind !== 'repair' && this.installed.has(id));
    return this.operations.start(id, { kind, isInstalled, failure }, () => {
      this.installed.add(id);
      if (kind === 'play') {
        instance.last_played = Math.floor(Date.now() / 1000);
        this.games.start(id);
      }
    });
  }

  private ensureIdle(id: string): void {
    if (this.operations.isBusy(id)) throw error('operation.already_running', { instance_id: id });
    if (this.games.isRunning(id)) throw error('game.already_running', { instance_id: id });
  }
}

function randomId(): string {
  const bytes = crypto.getRandomValues(new Uint8Array(8));
  return [...bytes].map((byte) => byte.toString(16).padStart(2, '0')).join('');
}

/** Not the real offline UUID (that is an MD5 in the core); only stable per name. */
function fakeUuid(name: string): string {
  const hex = [...name.padEnd(16, '_')]
    .slice(0, 16)
    .map((character) => character.charCodeAt(0).toString(16).padStart(2, '0'))
    .join('');
  return `${hex.slice(0, 8)}-${hex.slice(8, 12)}-3${hex.slice(13, 16)}-8${hex.slice(17, 20)}-${hex.slice(20, 32)}`;
}

