import {
  ApiError,
  createInstance,
  getInstanceLimits,
  listLoaders,
  listVersions,
  setAccount,
  type AccountDto,
  type InstanceDto,
  type InstanceLimitsDto,
  type LoaderChoiceDto,
  type LoaderOptionDto,
  type NewInstanceDto,
  type VersionDto,
  type VersionKindDto,
} from '../../lib/api';
import { errorField, type ErrorField } from './error-field';
import { kindsFor, type VersionFilter } from './version-list';

/** What the store needs from the core; the real functions by default, fakes in tests. */
export interface NewInstanceApi {
  listVersions(kinds: readonly VersionKindDto[]): Promise<VersionDto[]>;
  getInstanceLimits(): Promise<InstanceLimitsDto>;
  createInstance(request: NewInstanceDto): Promise<InstanceDto>;
  listLoaders(version: string): Promise<LoaderOptionDto[]>;
  setAccount(name: string): Promise<AccountDto>;
}

const realApi: NewInstanceApi = { listVersions, getInstanceLimits, createInstance, listLoaders, setAccount };

/** The versions of one group: loading, ready or failed. */
export type VersionsState =
  | { readonly status: 'loading' }
  | { readonly status: 'ready'; readonly versions: readonly VersionDto[] }
  | { readonly status: 'failed'; readonly error: ApiError };

/** What the mod loaders say about one Minecraft version. */
export type LoadersState =
  | { readonly status: 'loading' }
  | { readonly status: 'ready'; readonly options: readonly LoaderOptionDto[] }
  | { readonly status: 'failed'; readonly error: ApiError };

/** What the player wants to play: plain Minecraft, or with mods. ("A ready pack" comes later.) */
export type Kind = 'vanilla' | 'mods';

/** What happens once the instance exists: the game starts, or the mods screen opens. */
export type CreateIntent = 'play' | 'mods';

/** The loader the player picks; `auto` lets Infernales choose the one that works. */
export type LoaderPick = Extract<LoaderChoiceDto, 'auto' | 'fabric'>;

/** What the screen needs from the account, so the player name can be asked on the same screen. */
export interface AccountLink {
  /** Whether a player name is already saved. */
  hasAccount(): boolean;
  /** Runs once the screen saved a player name. */
  remember(account: AccountDto): void;
}

/** What `submit` needs from the app once an instance exists. */
export type CreatedHandler = (instance: InstanceDto, intent: CreateIntent) => void;

/** What `parsedMemory` answers for text that is not a whole number. */
const NOT_A_NUMBER = Symbol('not-a-number');

function toApiError(failure: unknown): ApiError {
  return failure instanceof ApiError ? failure : new ApiError('app.unknown_error');
}

/**
 * The "new instance" screen: one screen with the kind, the version, the name, the player name
 * (only while there is no account) and, inside "Advanced", the memory and the loader.
 */
export class NewInstanceStore {
  isOpen = $state(false);
  kind = $state<Kind>('vanilla');
  filter = $state<VersionFilter>('stable');
  selectedVersion = $state<string | null>(null);
  isVersionPickerOpen = $state(false);
  name = $state('');
  playerName = $state('');
  /** Memory as typed; empty means "the default". */
  memoryText = $state('');
  loaderPick = $state<LoaderPick>('auto');
  isAdvancedOpen = $state(false);
  limits = $state<InstanceLimitsDto | null>(null);
  isSaving = $state(false);
  /** Errors from the core, each shown next to its field. */
  errors = $state<Readonly<Partial<Record<ErrorField, ApiError>>>>({});
  // Replaced as a whole per group: a list of hundreds of versions needs no deep reactivity.
  private versionsByFilter = $state.raw<Readonly<Partial<Record<VersionFilter, VersionsState>>>>({});
  private loadersByVersion = $state.raw<Readonly<Record<string, LoadersState>>>({});

  /**
   * @param defaultName The suggested name, already translated.
   * @param account Whether there is a player name, and where to leave a new one.
   * @param onCreated Runs with the instance the core created and what to do next.
   */
  constructor(
    private readonly defaultName: () => string,
    private readonly account: AccountLink,
    private readonly onCreated: CreatedHandler,
    private readonly api: NewInstanceApi = realApi,
  ) {}

  /** The versions of the group being browsed. */
  get versions(): VersionsState {
    return this.versionsByFilter[this.filter] ?? { status: 'loading' };
  }

  /** Whether the player name must be asked here: there is no account yet. */
  get needsPlayerName(): boolean {
    return !this.account.hasAccount();
  }

  /** What the main button does: play right away, or go and choose mods. */
  get intent(): CreateIntent {
    return this.kind === 'mods' ? 'mods' : 'play';
  }

  /** What the loaders say about the selected version, when the player wants mods. */
  get loaders(): LoadersState | null {
    if (this.kind !== 'mods' || this.selectedVersion === null) return null;
    return this.loadersByVersion[this.selectedVersion] ?? { status: 'loading' };
  }

  /** Whether the loader service says no loader supports the selected version. */
  get hasNoLoader(): boolean {
    const loaders = this.loaders;
    return loaders?.status === 'ready' && loaders.options.length === 0;
  }

  /** The newest stable version, offered when the selected one has no mods; `null` if it is that one. */
  get suggestedVersion(): string | null {
    const stable = this.versionsByFilter.stable;
    const first = stable?.status === 'ready' ? stable.versions[0] : undefined;
    return first && first.id !== this.selectedVersion ? first.id : null;
  }

  /** Whether the screen can create the instance now. */
  get canSubmit(): boolean {
    return this.selectedVersion !== null && !this.isSaving && !this.hasNoLoader;
  }

  /** Opens the screen with everything chosen for the quick path and begins loading what it needs. */
  open(kind: Kind = 'vanilla'): void {
    this.kind = kind;
    this.filter = 'stable';
    this.selectedVersion = null;
    this.isVersionPickerOpen = false;
    this.isAdvancedOpen = false;
    this.loaderPick = 'auto';
    this.name = this.defaultName();
    this.playerName = '';
    this.memoryText = this.limits ? String(this.limits.recommended_memory_mb) : '';
    this.errors = {};
    this.isOpen = true;
    void this.loadLimits();
    void this.loadVersions('stable');
  }

  /** Closes the screen without creating anything. */
  close(): void {
    if (this.isSaving) return;
    this.isOpen = false;
  }

  /** Chooses plain Minecraft or Minecraft with mods. */
  setKind(kind: Kind): void {
    this.kind = kind;
    this.errors = {};
    if (kind === 'mods' && this.selectedVersion !== null) void this.loadLoaders(this.selectedVersion);
  }

  /** Shows or hides the list of versions. */
  toggleVersionPicker(): void {
    this.isVersionPickerOpen = !this.isVersionPickerOpen;
  }

  /** Browses another group of versions, loading it the first time. */
  async setFilter(filter: VersionFilter): Promise<void> {
    this.filter = filter;
    await this.loadVersions(filter);
  }

  /** Chooses a version of the list and closes the list. */
  selectVersion(id: string): void {
    this.selectedVersion = id;
    this.isVersionPickerOpen = false;
    this.errors = { ...this.errors, version: undefined, general: undefined };
    if (this.kind === 'mods') void this.loadLoaders(id);
  }

  /** Loads the versions of `filter`; a group already loaded is not asked for again unless `force`. */
  async loadVersions(filter: VersionFilter, force = false): Promise<void> {
    if (!force && this.versionsByFilter[filter]?.status === 'ready') {
      this.selectFirstIfNone(filter);
      return;
    }
    this.versionsByFilter = { ...this.versionsByFilter, [filter]: { status: 'loading' } };
    try {
      const versions = await this.api.listVersions(kindsFor(filter));
      this.versionsByFilter = { ...this.versionsByFilter, [filter]: { status: 'ready', versions } };
      this.selectFirstIfNone(filter);
    } catch (failure) {
      this.versionsByFilter = {
        ...this.versionsByFilter,
        [filter]: { status: 'failed', error: toApiError(failure) },
      };
    }
  }

  /** Asks which loaders support `version`, once per version. Also the retry after a failure. */
  async loadLoaders(version: string, force = false): Promise<void> {
    if (!force && this.loadersByVersion[version] !== undefined) return;
    this.loadersByVersion = { ...this.loadersByVersion, [version]: { status: 'loading' } };
    try {
      const options = await this.api.listLoaders(version);
      this.loadersByVersion = { ...this.loadersByVersion, [version]: { status: 'ready', options } };
    } catch (failure) {
      this.loadersByVersion = {
        ...this.loadersByVersion,
        [version]: { status: 'failed', error: toApiError(failure) },
      };
    }
  }

  /**
   * Saves the player name when it was asked, then creates the instance and hands it over. The
   * core validates every field; each error stays next to its field on this screen.
   */
  async submit(): Promise<void> {
    if (!this.canSubmit || this.selectedVersion === null) return;
    this.errors = {};
    const memory = this.parsedMemory();
    if (memory === NOT_A_NUMBER) {
      this.fail('memory', this.notANumberError());
      return;
    }
    this.isSaving = true;
    try {
      if (this.needsPlayerName) this.account.remember(await this.api.setAccount(this.playerName.trim()));
      const created = await this.api.createInstance({
        name: this.name,
        version: this.selectedVersion,
        loader: this.kind === 'mods' ? this.loaderPick : 'vanilla',
        memory_mb: memory,
      });
      this.isOpen = false;
      this.onCreated(created, this.intent);
    } catch (failure) {
      const error = toApiError(failure);
      this.fail(errorField(error.code), error);
    } finally {
      this.isSaving = false;
    }
  }

  private fail(field: ErrorField, error: ApiError): void {
    this.errors = { [field]: error };
    // The memory lives inside "Advanced": an error there must not stay hidden.
    if (field === 'memory') this.isAdvancedOpen = true;
    if (field === 'version') this.isVersionPickerOpen = true;
  }

  /** The memory typed, `null` when the field is empty (the recommended one is used), or `NOT_A_NUMBER`. */
  private parsedMemory(): number | null | typeof NOT_A_NUMBER {
    const text = this.memoryText.trim();
    if (text === '') return null;
    return /^\d+$/.test(text) ? Number(text) : NOT_A_NUMBER;
  }

  /** The core never sees text that is not a number, so this words the error with the same message as a value out of range. */
  private notANumberError(): ApiError {
    const params = { min: String(this.limits?.min_memory_mb ?? ''), max: String(this.limits?.max_memory_mb ?? '') };
    return new ApiError('instance.invalid_memory', params);
  }

  private selectFirstIfNone(filter: VersionFilter): void {
    const state = this.versionsByFilter[filter];
    const first = state?.status === 'ready' ? state.versions[0] : undefined;
    if (filter !== this.filter || this.selectedVersion !== null || !first) return;
    this.selectedVersion = first.id;
    if (this.kind === 'mods') void this.loadLoaders(first.id);
  }

  private async loadLimits(): Promise<void> {
    if (this.limits) return;
    try {
      this.limits = await this.api.getInstanceLimits();
      // The recommended memory is the starting value, unless the player already typed one.
      if (this.memoryText === '') this.memoryText = String(this.limits.recommended_memory_mb);
    } catch {
      // Without limits the form simply shows no hint: the core still validates the memory.
    }
  }
}
