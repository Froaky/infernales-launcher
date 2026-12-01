import {
  ApiError,
  getInstanceLimits,
  updateInstanceSettings,
  type InstanceDto,
  type InstanceLimitsDto,
  type InstanceSettingsDto,
} from '../../lib/api';
import {
  draftFromInstance,
  draftToSettings,
  isDraftChanged,
  settingsErrorField,
  type SettingsDraft,
  type SettingsField,
} from './settings-draft';

/** What the store needs from the core; the real functions by default, fakes in tests. */
export interface InstanceSettingsApi {
  getInstanceLimits(): Promise<InstanceLimitsDto>;
  updateInstanceSettings(instanceId: string, settings: InstanceSettingsDto): Promise<InstanceDto>;
}

const realApi: InstanceSettingsApi = { getInstanceLimits, updateInstanceSettings };

/** `saving` while the core answers; `saved` until the player edits again. */
export type SaveStatus = 'idle' | 'saving' | 'saved';

type FieldErrors = Readonly<Partial<Record<SettingsField, ApiError>>>;

function toApiError(failure: unknown): ApiError {
  return failure instanceof ApiError ? failure : new ApiError('app.unknown_error');
}

/**
 * The memory, JVM arguments and window of the instance being looked at, as a draft the
 * player edits and then saves. The core validates; its errors stay next to their field.
 */
export class InstanceSettingsStore {
  draft = $state<SettingsDraft | null>(null);
  limits = $state<InstanceLimitsDto | null>(null);
  status = $state<SaveStatus>('idle');
  errors = $state<FieldErrors>({});
  private instance: InstanceDto | null = null;

  /** @param onSaved Runs with the instance the core saved, so the list can show it. */
  constructor(
    private readonly onSaved: (instance: InstanceDto) => void,
    private readonly api: InstanceSettingsApi = realApi,
  ) {}

  /** Whether the draft has something the instance does not have yet. */
  get isChanged(): boolean {
    return this.draft !== null && this.instance !== null && isDraftChanged(this.draft, this.instance);
  }

  /**
   * Shows `instance`. Changing to another instance drops the draft of the previous one; the
   * same instance (after a save or a rename) keeps what the player is typing.
   */
  bind(instance: InstanceDto): void {
    const isAnother = this.instance?.id !== instance.id;
    this.instance = instance;
    if (isAnother || this.draft === null) this.reset();
    if (this.limits === null) void this.loadLimits();
  }

  /** Edits the draft; the "saved" notice and old errors no longer apply. */
  edit(changes: Partial<SettingsDraft>): void {
    if (this.draft === null) return;
    this.draft = { ...this.draft, ...changes };
    this.status = 'idle';
    this.errors = {};
  }

  /** Goes back to what the instance has saved. */
  reset(): void {
    this.draft = this.instance ? draftFromInstance(this.instance) : null;
    this.status = 'idle';
    this.errors = {};
  }

  /** Saves the draft. Does nothing while a save is running or when nothing changed. */
  async save(): Promise<void> {
    const instance = this.instance;
    if (this.draft === null || instance === null || this.status === 'saving' || !this.isChanged) return;
    const built = draftToSettings(this.draft, this.limits);
    if (!built.ok) {
      this.errors = { [built.field]: new ApiError(built.error.code, built.error.params) };
      return;
    }
    this.status = 'saving';
    this.errors = {};
    try {
      const saved = await this.api.updateInstanceSettings(instance.id, built.settings);
      if (this.instance?.id === instance.id) {
        this.instance = saved;
        this.draft = draftFromInstance(saved);
        this.status = 'saved';
      }
      this.onSaved(saved);
    } catch (failure) {
      const error = toApiError(failure);
      this.status = 'idle';
      this.errors = { [settingsErrorField(error.code)]: error };
    }
  }

  private async loadLimits(): Promise<void> {
    try {
      this.limits = await this.api.getInstanceLimits();
    } catch {
      // Without limits the form still works: the core validates every value.
    }
  }
}
