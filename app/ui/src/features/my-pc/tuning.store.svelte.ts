import {
  ApiError,
  applyTuning,
  recommendTuning,
  undoTuning,
  type InstanceDto,
  type SettingDto,
  type TuningAppliedDto,
  type TuningBackupDto,
  type TuningReportDto,
} from '../../lib/api';
import { initialTicks, settingsToApply, toggled } from './tuning-logic';

/** What the store needs from the core; the real functions by default, fakes in tests. */
export interface TuningApi {
  recommendTuning(instanceId: string): Promise<TuningReportDto>;
  applyTuning(instanceId: string, settings: readonly SettingDto[]): Promise<TuningAppliedDto>;
  undoTuning(instanceId: string): Promise<TuningBackupDto>;
}

const realApi: TuningApi = { recommendTuning, applyTuning, undoTuning };

/** The recommendation of the chosen instance: being calculated, ready or failed. */
export type TuningState =
  | { readonly status: 'idle' }
  | { readonly status: 'loading' }
  | { readonly status: 'ready'; readonly report: TuningReportDto }
  | { readonly status: 'failed'; readonly error: ApiError };

/** What the last action did, so the screen can say it: applied rows, or a step back. */
export type Outcome =
  | { readonly kind: 'applied'; readonly instanceId: string; readonly result: TuningAppliedDto }
  | { readonly kind: 'undone'; readonly instanceId: string; readonly backup: TuningBackupDto };

/** Where "Deshacer" is: not asked, waiting for the confirmation, or going back. */
export type UndoPhase = 'idle' | 'confirming' | 'undoing';

function toApiError(failure: unknown): ApiError {
  return failure instanceof ApiError ? failure : new ApiError('app.unknown_error');
}

/**
 * The "Mi PC" recommendation of one instance: which rows are ticked, applying them and going back.
 * Nothing is asked of the core until the screen opens (`ensureInstance`), and a change of instance
 * makes the answers of the previous one useless.
 */
export class TuningStore {
  instanceId = $state<string | null>(null);
  state = $state.raw<TuningState>({ status: 'idle' });
  ticks = $state.raw<ReadonlySet<SettingDto>>(new Set());
  outcome = $state.raw<Outcome | null>(null);
  /** The failure of applying or undoing, shown with a retry. */
  actionError = $state.raw<ApiError | null>(null);
  private failedAction: 'apply' | 'undo' | null = null;
  isApplying = $state(false);
  undoPhase = $state<UndoPhase>('idle');
  private token = 0;

  /**
   * @param instances The instances of the library that can be read.
   * @param onChanged Runs with an instance whose files changed, so the library shows it.
   * @param onModRecipe Continues with the mods plan of a recipe the player ticked.
   */
  constructor(
    private readonly instances: () => readonly InstanceDto[],
    private readonly onChanged: (instanceId: string) => void = () => {},
    private readonly onModRecipe: (instanceId: string, recipeId: string) => void = () => {},
    private readonly api: TuningApi = realApi,
  ) {}

  /** The chosen instance; `null` when the library has none or it was deleted. */
  get instance(): InstanceDto | null {
    return this.instances().find((candidate) => candidate.id === this.instanceId) ?? null;
  }

  /** The report once it is known. */
  get report(): TuningReportDto | null {
    return this.state.status === 'ready' ? this.state.report : null;
  }

  /** Whether the instance of the screen is the one that was just changed. */
  get lastOutcome(): Outcome | null {
    return this.outcome !== null && this.outcome.instanceId === this.instanceId ? this.outcome : null;
  }

  /** How many rows are ticked. */
  get tickedCount(): number {
    const report = this.report;
    return report === null ? 0 : settingsToApply(report, this.ticks).length;
  }

  /** Whether "Deshacer" can be used: the core has a copy to go back to. */
  get canUndo(): boolean {
    return this.report?.last_backup != null;
  }

  /**
   * Makes sure the screen has an instance — the one it had, else `preferredId`, else the first
   * one with a loader, else the first — and calculates its recommendation the first time.
   */
  ensureInstance(preferredId: string | null): void {
    if (this.instance === null) {
      const all = this.instances();
      const chosen = all.find((candidate) => candidate.id === preferredId) ?? all.find((candidate) => candidate.loader !== 'vanilla') ?? all[0];
      if ((chosen?.id ?? null) !== this.instanceId) {
        this.instanceId = chosen?.id ?? null;
        this.state = { status: 'idle' };
      }
    }
    if (this.state.status === 'idle' && this.instanceId !== null) void this.load();
  }

  /** Works on another instance. Not while an action is running. */
  select(instanceId: string): void {
    if (this.isApplying || this.undoPhase === 'undoing' || this.instanceId === instanceId) return;
    this.instanceId = instanceId;
    this.actionError = null;
    this.undoPhase = 'idle';
    void this.load();
  }

  /** Works on `instanceId`, as when the player comes from the instance panel. */
  openFor(instanceId: string): void {
    if (this.instanceId !== instanceId) this.select(instanceId);
    else this.refreshIfLoaded();
  }

  /** Reads the recommendation again when the screen comes back, since the files may have changed meanwhile. */
  refreshIfLoaded(): void {
    if (this.report !== null && !this.isApplying && this.undoPhase === 'idle') void this.refresh();
  }

  /** Calculates the recommendation again, keeping the table on screen meanwhile (a correction of the computer). */
  reload(): Promise<void> {
    return this.refresh();
  }

  /** Calculates the recommendation again after a failure, or for the first time. */
  retry(): Promise<void> {
    return this.load();
  }

  /** Ticks or unticks a row; a row that would change nothing cannot be ticked. */
  toggle(setting: SettingDto): void {
    const report = this.report;
    if (report === null || this.isApplying) return;
    this.ticks = toggled(this.ticks, report.recommendations, setting);
  }

  /** Applies the ticked rows to the instance. The mods are only offered: nothing is installed here. */
  async apply(): Promise<void> {
    const report = this.report;
    const instanceId = this.instanceId;
    if (report === null || instanceId === null || this.isApplying || this.undoPhase !== 'idle') return;
    const settings = settingsToApply(report, this.ticks);
    if (settings.length === 0) return;
    this.isApplying = true;
    this.actionError = null;
    try {
      const result = await this.api.applyTuning(instanceId, settings);
      this.outcome = { kind: 'applied', instanceId, result };
      if (result.backup !== null) this.onChanged(instanceId);
      await this.refresh();
    } catch (failure) {
      this.actionError = toApiError(failure);
      this.failedAction = 'apply';
    } finally {
      this.isApplying = false;
    }
  }

  /** Tries again what failed: applying, or asking to undo (the confirmation comes back). */
  retryAction(): Promise<void> {
    const failed = this.failedAction;
    this.actionError = null;
    this.failedAction = null;
    if (failed === 'undo') this.askUndo();
    return failed === 'apply' ? this.apply() : Promise.resolve();
  }

  /** Goes on with the performance mods of the last result: plans the recipe and asks to confirm. */
  continueWithMods(): void {
    const outcome = this.lastOutcome;
    if (outcome?.kind !== 'applied' || outcome.result.mod_recipe === null) return;
    this.onModRecipe(outcome.instanceId, outcome.result.mod_recipe);
  }

  /** Asks the player to confirm going back; nothing is restored yet. */
  askUndo(): void {
    if (this.canUndo && !this.isApplying && this.undoPhase === 'idle') {
      this.actionError = null;
      this.undoPhase = 'confirming';
    }
  }

  /** Closes the confirmation without restoring anything. */
  cancelUndo(): void {
    if (this.undoPhase === 'confirming') this.undoPhase = 'idle';
  }

  /** Restores the last copy, exactly. */
  async confirmUndo(): Promise<void> {
    const instanceId = this.instanceId;
    if (instanceId === null || this.undoPhase !== 'confirming') return;
    this.undoPhase = 'undoing';
    this.actionError = null;
    try {
      const backup = await this.api.undoTuning(instanceId);
      this.outcome = { kind: 'undone', instanceId, backup };
      this.onChanged(instanceId);
      await this.refresh();
    } catch (failure) {
      this.actionError = toApiError(failure);
      this.failedAction = 'undo';
    } finally {
      this.undoPhase = 'idle';
    }
  }

  private load(): Promise<void> {
    this.state = { status: 'loading' };
    return this.refresh();
  }

  private async refresh(): Promise<void> {
    const instanceId = this.instanceId;
    if (instanceId === null) return;
    const token = ++this.token;
    try {
      const report = await this.api.recommendTuning(instanceId);
      if (token !== this.token) return;
      this.state = { status: 'ready', report };
      this.ticks = initialTicks(report.recommendations);
    } catch (failure) {
      if (token !== this.token) return;
      this.state = { status: 'failed', error: toApiError(failure) };
      this.ticks = new Set();
    }
  }
}
