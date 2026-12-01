import { ApiError, listRecipes, type InstanceDto, type RecipeDto } from '../../lib/api';
import type { InstalledModsStore } from './installed-mods.store.svelte';
import type { InstallTrayStore } from './install-tray.store.svelte';
import type { ModSearchStore } from './mod-search.store.svelte';

/** What the store needs from the core; the real function by default, a fake in tests. */
export interface ModsApi {
  listRecipes(): Promise<RecipeDto[]>;
}

const realApi: ModsApi = { listRecipes };

/** The three ways into the mods of an instance. */
export type ModsView = 'recipes' | 'search' | 'installed';

/** The recipes: loading, ready or failed. */
export type RecipesState =
  | { readonly status: 'idle' }
  | { readonly status: 'ready'; readonly recipes: readonly RecipeDto[] }
  | { readonly status: 'failed'; readonly error: ApiError };

/**
 * The Mods tab: which instance it works on, which of its three screens is open and the recipes.
 * The search, the tray and the installed list are their own stores; this one points them all at
 * the same instance.
 */
export class ModsStore {
  instanceId = $state<string | null>(null);
  view = $state<ModsView>('recipes');
  recipes = $state.raw<RecipesState>({ status: 'idle' });
  private pointedId: string | null = null;

  /**
   * @param instances The instances of the library that can be read.
   * @param parts The stores of the three screens and the tray, pointed at the chosen instance.
   * @param onCreateWithMods Opens the new instance screen with mods already chosen.
   */
  constructor(
    private readonly instances: () => readonly InstanceDto[],
    private readonly parts: {
      readonly search: ModSearchStore;
      readonly tray: InstallTrayStore;
      readonly installed: InstalledModsStore;
    },
    private readonly onCreateWithMods: () => void,
    private readonly api: ModsApi = realApi,
  ) {}

  /** The instance the tab works on; `null` when the library has none. */
  get instance(): InstanceDto | null {
    return this.instances().find((candidate) => candidate.id === this.instanceId) ?? null;
  }

  /** Whether the instance is plain Minecraft, so it cannot have mods. */
  get needsLoader(): boolean {
    return this.instance !== null && this.instance.loader === 'vanilla';
  }

  /** Whether the instance cannot be changed right now because mods are being installed in it. */
  get isLocked(): boolean {
    return this.instanceId !== null && this.parts.tray.isBusy(this.instanceId);
  }

  /** The slugs of the mods of a recipe. */
  recipeSlugs = (recipeId: string): readonly string[] => {
    const state = this.recipes;
    return state.status === 'ready' ? (state.recipes.find((recipe) => recipe.id === recipeId)?.mods.map((mod) => mod.slug) ?? []) : [];
  };

  /**
   * Makes sure the tab has an instance: the one it had, else `preferredId`, else the first one
   * with a loader, else the first one. Also reads the recipes the first time, and points the
   * other stores at the instance once the library knows it (a new one arrives a moment late).
   */
  ensureInstance(preferredId: string | null): void {
    void this.loadRecipes();
    const all = this.instances();
    if (this.instance === null) {
      const preferred = all.find((candidate) => candidate.id === preferredId);
      const chosen = preferred ?? all.find((candidate) => candidate.loader !== 'vanilla') ?? all[0];
      this.instanceId = chosen?.id ?? null;
    }
    this.repoint();
  }

  /** Works on another instance. Not while mods are being installed in the current one. */
  selectInstance(instanceId: string): void {
    if (this.isLocked || this.instanceId === instanceId) return;
    this.instanceId = instanceId;
    this.repoint();
  }

  // The search, the tray and the list only work with an instance that has a loader.
  private repoint(): void {
    const instance = this.instance;
    const target = instance !== null && instance.loader !== 'vanilla' ? instance.id : null;
    if (target === this.pointedId) return;
    this.pointedId = target;
    this.parts.search.setInstance(target);
    this.parts.tray.setInstance(target);
    void this.parts.installed.setInstance(target);
  }

  /** Opens the tab on `view` for `instanceId`, as when an instance with mods was just created. */
  openFor(instanceId: string, view: ModsView): void {
    this.selectInstance(instanceId);
    this.setView(view);
  }

  /** Shows one of the three screens. */
  setView(view: ModsView): void {
    this.view = view;
    if (view === 'search') void this.parts.search.ensureLoaded();
    if (view !== 'search') this.parts.search.closeDetail();
    // A jar the player added by hand, or removed, while the tab was closed shows up here.
    if (view === 'installed') void this.parts.installed.load();
  }

  /** Offers to create an instance with mods, from an instance that cannot have them. */
  createWithMods(): void {
    this.onCreateWithMods();
  }

  /** Reads the recipes once; asking again after a failure is the retry. */
  async loadRecipes(): Promise<void> {
    if (this.recipes.status === 'ready') return;
    try {
      this.recipes = { status: 'ready', recipes: await this.api.listRecipes() };
    } catch (failure) {
      this.recipes = { status: 'failed', error: failure instanceof ApiError ? failure : new ApiError('app.unknown_error') };
    }
  }
}
