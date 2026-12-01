import {
  ApiError,
  createInstance,
  getInstanceLimits,
  listVersions,
  type InstanceDto,
  type InstanceLimitsDto,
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
}

const realApi: NewInstanceApi = { listVersions, getInstanceLimits, createInstance };

/** The versions of one group: loading, ready or failed. */
export type VersionsState =
  | { readonly status: 'loading' }
  | { readonly status: 'ready'; readonly versions: readonly VersionDto[] }
  | { readonly status: 'failed'; readonly error: ApiError };

/** The steps of the wizard, in order. */
export type Step = 1 | 2 | 3;

const LAST_STEP: Step = 3;

function toApiError(failure: unknown): ApiError {
  return failure instanceof ApiError ? failure : new ApiError('app.unknown_error');
}

/** The "new instance" wizard: game type, version, then name and memory. */
export class NewInstanceStore {
  isOpen = $state(false);
  step = $state<Step>(1);
  filter = $state<VersionFilter>('stable');
  selectedVersion = $state<string | null>(null);
  name = $state('');
  /** Memory as typed; empty means "the default". */
  memoryText = $state('');
  limits = $state<InstanceLimitsDto | null>(null);
  isSaving = $state(false);
  /** Errors from the core, each shown next to its field. */
  errors = $state<Readonly<Partial<Record<ErrorField, ApiError>>>>({});
  // Replaced as a whole per group: a list of hundreds of versions needs no deep reactivity.
  private versionsByFilter = $state.raw<Readonly<Partial<Record<VersionFilter, VersionsState>>>>({});

  /**
   * @param defaultName The suggested name, already translated.
   * @param onCreated Runs with the instance the core created.
   */
  constructor(
    private readonly defaultName: () => string,
    private readonly onCreated: (instance: InstanceDto) => void,
    private readonly api: NewInstanceApi = realApi,
  ) {}

  /** The versions of the group being browsed. */
  get versions(): VersionsState {
    return this.versionsByFilter[this.filter] ?? { status: 'loading' };
  }

  /** Whether "Next" can move on from the current step. */
  get canContinue(): boolean {
    return this.step !== 2 || this.selectedVersion !== null;
  }

  /** Opens the wizard from the start and begins loading what it needs. */
  open(): void {
    this.step = 1;
    this.filter = 'stable';
    this.selectedVersion = null;
    this.name = this.defaultName();
    this.memoryText = this.limits ? String(this.limits.recommended_memory_mb) : '';
    this.errors = {};
    this.isOpen = true;
    void this.loadLimits();
    void this.loadVersions('stable');
  }

  /** Closes the wizard without creating anything. */
  close(): void {
    if (this.isSaving) return;
    this.isOpen = false;
  }

  /** Goes to the next step, or creates the instance on the last one. */
  async advance(): Promise<void> {
    if (!this.canContinue) return;
    if (this.step === LAST_STEP) return this.submit();
    this.step = (this.step + 1) as Step;
  }

  /** Goes back one step. */
  back(): void {
    if (this.step > 1) this.step = (this.step - 1) as Step;
  }

  /** Browses another group of versions, loading it the first time. */
  async setFilter(filter: VersionFilter): Promise<void> {
    this.filter = filter;
    this.selectedVersion = null;
    await this.loadVersions(filter);
  }

  /** Chooses a version of the list. */
  selectVersion(id: string): void {
    this.selectedVersion = id;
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

  /** Creates the instance. The core validates; its errors stay next to their fields. */
  async submit(): Promise<void> {
    if (this.isSaving || this.selectedVersion === null) return;
    this.isSaving = true;
    this.errors = {};
    try {
      const created = await this.api.createInstance({
        name: this.name,
        version: this.selectedVersion,
        // The screens for choosing a loader come later; until then every instance is vanilla.
        loader: 'vanilla',
        memory_mb: this.parsedMemory(),
      });
      this.isOpen = false;
      this.onCreated(created);
    } catch (failure) {
      const error = toApiError(failure);
      const field = errorField(error.code);
      this.errors = { [field]: error };
      if (field === 'version') this.step = 2;
    } finally {
      this.isSaving = false;
    }
  }

  private parsedMemory(): number | null {
    const text = this.memoryText.trim();
    if (text === '') return null;
    const megabytes = Number(text);
    return Number.isFinite(megabytes) ? megabytes : null;
  }

  private selectFirstIfNone(filter: VersionFilter): void {
    const state = this.versionsByFilter[filter];
    const first = state?.status === 'ready' ? state.versions[0] : undefined;
    if (filter === this.filter && this.selectedVersion === null && first) this.selectedVersion = first.id;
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
