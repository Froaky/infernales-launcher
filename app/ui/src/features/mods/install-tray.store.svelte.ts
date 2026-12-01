import {
  ApiError,
  cancelOperation,
  installMods,
  onOperationFinished,
  onOperationProgress,
  planModInstall,
  planModUpdates,
  updateMods,
  type ModInstallReportDto,
  type ModPlanDto,
  type ModSelectionDto,
  type OperationFinishedEvent,
  type OperationId,
  type OperationProgressEvent,
  type Unlisten,
} from '../../lib/api';
import { isUpToDate, summarizePlan } from './plan-summary';
import {
  isPicked,
  toSelection,
  withoutProject,
  withProject,
  type ProjectKeys,
  type TraySource,
} from './tray-source';

/** What the tray needs from the core; the real functions by default, fakes in tests. */
export interface TrayApi {
  planModInstall(instanceId: string, selection: ModSelectionDto): Promise<ModPlanDto>;
  planModUpdates(instanceId: string, projectIds: readonly string[] | null): Promise<ModPlanDto>;
  installMods(instanceId: string, selection: ModSelectionDto): Promise<OperationId>;
  updateMods(instanceId: string, projectIds: readonly string[] | null): Promise<OperationId>;
  cancelOperation(operationId: OperationId): Promise<void>;
  onOperationProgress(handler: (event: OperationProgressEvent) => void): Promise<Unlisten>;
  onOperationFinished(handler: (event: OperationFinishedEvent) => void): Promise<Unlisten>;
}

const realApi: TrayApi = {
  planModInstall, planModUpdates, installMods, updateMods, cancelOperation, onOperationProgress, onOperationFinished,
};

/** Where the "to install" tray is. Nothing is installed without passing through `ready`. */
export type TrayState =
  | { readonly phase: 'idle' }
  | { readonly phase: 'planning'; readonly source: TraySource }
  | { readonly phase: 'ready'; readonly source: TraySource; readonly plan: ModPlanDto }
  | { readonly phase: 'plan-failed'; readonly source: TraySource; readonly error: ApiError }
  /** An update found every mod on its newest version. */
  | { readonly phase: 'up-to-date' }
  | {
      readonly phase: 'installing';
      readonly source: TraySource;
      readonly plan: ModPlanDto;
      readonly operationId: OperationId | null;
      readonly progress: OperationProgressEvent | null;
      readonly isCancelling: boolean;
    }
  | { readonly phase: 'cancelled'; readonly source: TraySource; readonly plan: ModPlanDto }
  | { readonly phase: 'install-failed'; readonly source: TraySource; readonly plan: ModPlanDto; readonly error: ApiError }
  | { readonly phase: 'done'; readonly report: ModInstallReportDto };

const IDLE: TrayState = { phase: 'idle' };
const EMPTY_REPORT: ModInstallReportDto = { mods: [], skipped: [], downloaded_bytes: 0 };

function toApiError(failure: unknown): ApiError {
  return failure instanceof ApiError ? failure : new ApiError('app.unknown_error');
}

/**
 * The "to install" tray of the selected instance: it plans what the player chose (a recipe, some
 * mods or the updates), shows the plan and only installs after the player confirms it.
 */
export class InstallTrayStore {
  state = $state<TrayState>(IDLE);
  private instanceId: string | null = null;
  private isListening = false;
  /** Makes the answer of an older plan useless once a newer one was asked for. */
  private planToken = 0;

  /**
   * @param recipeSlugs The slugs of the mods of a recipe, to add a mod to a recipe.
   * @param onFinished Runs when a mods operation ends, with the instance and how it ended.
   */
  constructor(
    private readonly recipeSlugs: (recipeId: string) => readonly string[],
    private readonly onFinished: (instanceId: string, outcome: OperationFinishedEvent['outcome']) => void = () => {},
    private readonly api: TrayApi = realApi,
  ) {}

  /** Whether the tray is installing in `instanceId`, so the game and the settings must wait. */
  isBusy(instanceId: string): boolean {
    return this.instanceId === instanceId && this.state.phase === 'installing';
  }

  /** The mods picked one by one, so the search can show them as added. */
  get source(): TraySource | null {
    const state = this.state;
    return state.phase === 'planning' || state.phase === 'ready' || state.phase === 'plan-failed' ? state.source : null;
  }

  /** Whether one mod, named by any of `keys`, is among the ones picked. */
  isPicked(keys: ProjectKeys): boolean {
    return isPicked(this.source, keys);
  }

  /** Starts listening to the events of the core. Safe to call more than once. */
  async start(): Promise<void> {
    if (this.isListening) return;
    this.isListening = true;
    await Promise.all([
      this.api.onOperationProgress((event) => this.progress(event)),
      this.api.onOperationFinished((event) => this.finish(event)),
    ]);
  }

  /** Points the tray at another instance; what was planned for the previous one is forgotten. */
  setInstance(instanceId: string | null): void {
    if (this.instanceId === instanceId) return;
    if (this.state.phase === 'installing') return;
    this.instanceId = instanceId;
    this.planToken += 1;
    this.state = IDLE;
  }

  /** Plans a recipe. */
  chooseRecipe(recipeId: string): Promise<void> {
    return this.plan({ kind: 'recipe', recipeId });
  }

  /** Adds a mod to the ones picked and plans again. */
  addPick(id: string): Promise<void> {
    return this.plan(withProject(this.source, id, this.recipeSlugs));
  }

  /** Takes a mod, named by any of `keys`, out of the ones picked and plans again. */
  async removePick(keys: ProjectKeys): Promise<void> {
    const rest = withoutProject(this.source, keys, this.recipeSlugs);
    if (rest === null) this.clear();
    else await this.plan(rest);
  }

  /** Plans the update of `projectIds`, or of every installed mod when `null`. */
  updateAll(projectIds: readonly string[] | null = null): Promise<void> {
    return this.plan({ kind: 'updates', ids: projectIds });
  }

  /** Plans again whatever failed to plan. */
  retryPlan(): Promise<void> {
    const state = this.state;
    return state.phase === 'plan-failed' ? this.plan(state.source) : Promise.resolve();
  }

  /** Empties the tray. Does nothing while installing. */
  clear(): void {
    if (this.state.phase === 'installing') return;
    this.planToken += 1;
    this.state = IDLE;
  }

  /** Installs what the plan on screen says. The only way anything gets installed. */
  async confirm(): Promise<void> {
    const state = this.state;
    const canConfirm = state.phase === 'ready' || state.phase === 'cancelled' || state.phase === 'install-failed';
    if (!canConfirm || this.instanceId === null || !summarizePlan(state.plan).hasChanges) return;
    const { source, plan } = state;
    const instanceId = this.instanceId;
    this.state = { phase: 'installing', source, plan, operationId: null, progress: null, isCancelling: false };
    try {
      const selection = toSelection(source);
      const operationId =
        selection === null
          ? await this.api.updateMods(instanceId, source.kind === 'updates' ? source.ids : null)
          : await this.api.installMods(instanceId, selection);
      const now = this.state;
      if (now.phase === 'installing' && now.operationId === null) this.state = { ...now, operationId };
    } catch (failure) {
      this.state = { phase: 'install-failed', source, plan, error: toApiError(failure) };
    }
  }

  /** Asks the core to stop the installation in course. */
  async cancel(): Promise<void> {
    const state = this.state;
    if (state.phase !== 'installing' || state.operationId === null || state.isCancelling) return;
    this.state = { ...state, isCancelling: true };
    try {
      await this.api.cancelOperation(state.operationId);
    } catch {
      // It already ended: its own `finished` event settles the state.
    }
  }

  /** Closes the result of a finished installation. */
  dismiss(): void {
    if (this.state.phase === 'installing' || this.state.phase === 'planning') return;
    this.state = IDLE;
  }

  private async plan(source: TraySource): Promise<void> {
    const instanceId = this.instanceId;
    if (instanceId === null || this.state.phase === 'installing') return;
    const token = ++this.planToken;
    this.state = { phase: 'planning', source };
    try {
      const selection = toSelection(source);
      const plan =
        selection === null
          ? await this.api.planModUpdates(instanceId, source.kind === 'updates' ? source.ids : null)
          : await this.api.planModInstall(instanceId, selection);
      if (token !== this.planToken) return;
      this.state = source.kind === 'updates' && isUpToDate(plan) ? { phase: 'up-to-date' } : { phase: 'ready', source, plan };
    } catch (failure) {
      if (token !== this.planToken) return;
      this.state = { phase: 'plan-failed', source, error: toApiError(failure) };
    }
  }

  private progress(event: OperationProgressEvent): void {
    const state = this.state;
    if (state.phase !== 'installing' || event.instance_id !== this.instanceId) return;
    if (state.operationId !== null && state.operationId !== event.operation_id) return;
    this.state = { ...state, operationId: event.operation_id, progress: event };
  }

  private finish(event: OperationFinishedEvent): void {
    const state = this.state;
    const isOwn =
      state.phase === 'installing' &&
      event.instance_id === this.instanceId &&
      (state.operationId === null || state.operationId === event.operation_id);
    if (!isOwn) return;
    const { source, plan } = state;
    if (event.outcome === 'completed') this.state = { phase: 'done', report: event.mods ?? EMPTY_REPORT };
    else if (event.outcome === 'cancelled') this.state = { phase: 'cancelled', source, plan };
    else this.state = { phase: 'install-failed', source, plan, error: toApiError(event.error ? new ApiError(event.error.code, event.error.params) : null) };
    this.onFinished(event.instance_id, event.outcome);
  }
}
