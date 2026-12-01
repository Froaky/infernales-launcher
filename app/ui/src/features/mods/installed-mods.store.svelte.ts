import {
  ApiError,
  listInstanceMods,
  planModRemoval,
  removeMods,
  type InstanceModsDto,
  type ModRemovalDto,
  type ModRemovalPlanDto,
} from '../../lib/api';
import { idsWithDependents } from './removal';

/** What the store needs from the core; the real functions by default, fakes in tests. */
export interface InstalledApi {
  listInstanceMods(instanceId: string): Promise<InstanceModsDto>;
  planModRemoval(instanceId: string, projectIds: readonly string[]): Promise<ModRemovalPlanDto>;
  removeMods(instanceId: string, projectIds: readonly string[], removeOrphans: boolean): Promise<ModRemovalDto>;
}

const realApi: InstalledApi = { listInstanceMods, planModRemoval, removeMods };

/** The mods of the selected instance. */
export type InstalledState =
  | { readonly status: 'idle' }
  | { readonly status: 'loading' }
  | { readonly status: 'ready'; readonly mods: InstanceModsDto }
  | { readonly status: 'failed'; readonly error: ApiError };

/** Where a removal is: asking the core what it would do, waiting for the player, or doing it. */
export type RemovalState =
  | { readonly phase: 'planning' }
  | {
      readonly phase: 'asking';
      readonly ids: readonly string[];
      readonly plan: ModRemovalPlanDto;
      /** Whether the dependencies nobody needs any more go too; off until the player says so. */
      readonly withOrphans: boolean;
      readonly error: ApiError | null;
    }
  | { readonly phase: 'removing'; readonly ids: readonly string[]; readonly plan: ModRemovalPlanDto }
  | { readonly phase: 'failed'; readonly error: ApiError };

function toApiError(failure: unknown): ApiError {
  return failure instanceof ApiError ? failure : new ApiError('app.unknown_error');
}

/**
 * The mods installed in the selected instance, how many each instance has, and the removal
 * flow: the core says who needs what, and nothing goes without the player agreeing.
 */
export class InstalledModsStore {
  state = $state.raw<InstalledState>({ status: 'idle' });
  removal = $state.raw<RemovalState | null>(null);
  private counts = $state.raw<Readonly<Record<string, number>>>({});
  private instanceId: string | null = null;
  private loadToken = 0;

  /**
   * @param onChanged Runs after mods were removed, with the instance.
   */
  constructor(
    private readonly onChanged: (instanceId: string) => void = () => {},
    private readonly api: InstalledApi = realApi,
  ) {}

  /** How many mods an instance has (installed by Infernales and added by hand); `undefined` if not read. */
  countOf(instanceId: string): number | undefined {
    return this.counts[instanceId];
  }

  /** Points the store at another instance and reads its mods. */
  async setInstance(instanceId: string | null): Promise<void> {
    if (this.instanceId === instanceId) return;
    this.instanceId = instanceId;
    this.removal = null;
    if (instanceId === null) {
      this.state = { status: 'idle' };
      return;
    }
    await this.load();
  }

  /** Reads the mods of the selected instance again, after something changed them. */
  async load(): Promise<void> {
    const instanceId = this.instanceId;
    if (instanceId === null) return;
    const token = ++this.loadToken;
    this.state = { status: 'loading' };
    try {
      const mods = await this.api.listInstanceMods(instanceId);
      if (token !== this.loadToken) return;
      this.state = { status: 'ready', mods };
      this.counts = { ...this.counts, [instanceId]: mods.installed.length + mods.external.length };
    } catch (failure) {
      if (token === this.loadToken) this.state = { status: 'failed', error: toApiError(failure) };
    }
  }

  /** Reads how many mods each of `instanceIds` has, for the library; a failure just leaves it unknown. */
  async loadCounts(instanceIds: readonly string[]): Promise<void> {
    const missing = instanceIds.filter((id) => this.counts[id] === undefined);
    const read = await Promise.all(
      missing.map(async (id) => {
        try {
          const mods = await this.api.listInstanceMods(id);
          return [id, mods.installed.length + mods.external.length] as const;
        } catch {
          return null;
        }
      }),
    );
    const found = read.filter((entry): entry is readonly [string, number] => entry !== null);
    if (found.length > 0) this.counts = { ...this.counts, ...Object.fromEntries(found) };
  }

  /** Asks the core what removing `ids` would do and shows it; nothing is removed yet. */
  async askRemoval(ids: readonly string[]): Promise<void> {
    const instanceId = this.instanceId;
    if (instanceId === null) return;
    this.removal = { phase: 'planning' };
    try {
      const plan = await this.api.planModRemoval(instanceId, ids);
      this.removal = { phase: 'asking', ids, plan, withOrphans: false, error: null };
    } catch (failure) {
      this.removal = { phase: 'failed', error: toApiError(failure) };
    }
  }

  /** Adds to the removal the mods that need the ones blocked, and asks the core again. */
  async includeDependents(): Promise<void> {
    const state = this.removal;
    if (state?.phase !== 'asking') return;
    await this.askRemoval(idsWithDependents(state.ids, state.plan.blocked));
  }

  /** Whether the dependencies nobody needs any more are removed too. */
  setWithOrphans(withOrphans: boolean): void {
    const state = this.removal;
    if (state?.phase === 'asking') this.removal = { ...state, withOrphans };
  }

  /** Removes what the dialog shows. Refused while something still needs a mod to remove. */
  async confirmRemoval(): Promise<void> {
    const state = this.removal;
    const instanceId = this.instanceId;
    if (state?.phase !== 'asking' || instanceId === null || !state.plan.is_allowed) return;
    this.removal = { phase: 'removing', ids: state.ids, plan: state.plan };
    try {
      await this.api.removeMods(instanceId, state.ids, state.withOrphans);
      this.removal = null;
      await this.load();
      this.onChanged(instanceId);
    } catch (failure) {
      this.removal = { ...state, error: toApiError(failure) };
    }
  }

  /** Closes the removal dialog without removing anything. */
  cancelRemoval(): void {
    if (this.removal?.phase === 'removing') return;
    this.removal = null;
  }
}
