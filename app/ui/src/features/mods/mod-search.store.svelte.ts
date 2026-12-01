import {
  ApiError,
  getMod,
  getModIcon,
  planModInstall,
  searchMods,
  type ModDetailDto,
  type ModPlanDto,
  type ModProjectDto,
  type ModRefDto,
  type ModSearchResultsDto,
  type ModSortDto,
} from '../../lib/api';
import { pageCount, PAGE_SIZE } from './search-page';

/** What the search needs from the core; the real functions by default, fakes in tests. */
export interface SearchApi {
  searchMods(instanceId: string, query: { text: string; order: ModSortDto; offset: number; limit: number }): Promise<ModSearchResultsDto>;
  getMod(instanceId: string, projectId: string): Promise<ModDetailDto>;
  getModIcon(projectId: string): Promise<string>;
  planModInstall(instanceId: string, selection: { kind: 'projects'; project_ids: string[] }): Promise<ModPlanDto>;
}

const realApi: SearchApi = { searchMods, getMod, getModIcon, planModInstall };

/** The page of results being shown. */
export type ResultsState =
  | { readonly status: 'idle' }
  | { readonly status: 'loading' }
  | { readonly status: 'ready'; readonly results: ModSearchResultsDto }
  | { readonly status: 'failed'; readonly error: ApiError };

/** The icon of a mod: on its way, here, or none (it has none or it could not be loaded). */
export type IconState = { readonly status: 'loading' } | { readonly status: 'ready'; readonly src: string } | { readonly status: 'none' };

/** The detail of one mod; the part the core answers comes after the part the search already had. */
export interface DetailState {
  readonly project: ModProjectDto;
  readonly detail: { readonly status: 'loading' } | { readonly status: 'ready'; readonly value: ModDetailDto } | { readonly status: 'failed'; readonly error: ApiError };
  /** What the mod needs, from the plan of installing it alone; `null` while unknown. */
  readonly needs: readonly ModRefDto[] | null;
}

/** How many icons are asked for at the same time. */
const ICON_CONCURRENCY = 4;
/** The order the search starts with. */
const DEFAULT_ORDER: ModSortDto = 'downloads';

function toApiError(failure: unknown): ApiError {
  return failure instanceof ApiError ? failure : new ApiError('app.unknown_error');
}

/**
 * The search of mods for one instance: text, order and page, the icons of what is on screen
 * (asked one by one, on demand) and the detail of one mod. Only asks Modrinth when called.
 */
export class ModSearchStore {
  text = $state('');
  order = $state<ModSortDto>(DEFAULT_ORDER);
  page = $state(0);
  results = $state.raw<ResultsState>({ status: 'idle' });
  detail = $state.raw<DetailState | null>(null);
  private icons = $state.raw<Readonly<Record<string, IconState>>>({});
  private instanceId: string | null = null;
  private searchToken = 0;
  private detailToken = 0;
  private readonly iconQueue: string[] = [];
  private iconsInFlight = 0;

  constructor(private readonly api: SearchApi = realApi) {}

  /** How many pages the current results have. */
  get pageCount(): number {
    return this.results.status === 'ready' ? pageCount(this.results.results.total) : 0;
  }

  /** The icon state of a mod, `undefined` when nobody asked yet. */
  iconOf(projectId: string): IconState | undefined {
    return this.icons[projectId];
  }

  /** Points the search at another instance; the results and the open detail are forgotten. */
  setInstance(instanceId: string | null): void {
    if (this.instanceId === instanceId) return;
    this.instanceId = instanceId;
    this.searchToken += 1;
    this.detailToken += 1;
    this.results = { status: 'idle' };
    this.detail = null;
    this.page = 0;
  }

  /** Searches the first time the screen opens; later it keeps what it has. */
  async ensureLoaded(): Promise<void> {
    if (this.results.status === 'idle') await this.search();
  }

  /** Searches `text` from the first page. */
  async search(): Promise<void> {
    this.page = 0;
    await this.load();
  }

  /** Changes the order and searches again from the first page. */
  async setOrder(order: ModSortDto): Promise<void> {
    this.order = order;
    await this.search();
  }

  /** Shows another page of the same search. */
  async goToPage(page: number): Promise<void> {
    if (page < 0 || (this.pageCount > 0 && page >= this.pageCount)) return;
    this.page = page;
    await this.load();
  }

  /** Searches the same page again, after a failure. */
  retry(): Promise<void> {
    return this.load();
  }

  /** Asks for the icon of `projectId` once; the queue lets only a few go at the same time. */
  requestIcon(projectId: string): void {
    if (this.icons[projectId] !== undefined) return;
    this.icons = { ...this.icons, [projectId]: { status: 'loading' } };
    this.iconQueue.push(projectId);
    this.drainIcons();
  }

  /** Opens the detail of a mod the search showed. */
  async openDetail(project: ModProjectDto): Promise<void> {
    const instanceId = this.instanceId;
    if (instanceId === null) return;
    const token = ++this.detailToken;
    this.detail = { project, detail: { status: 'loading' }, needs: null };
    const [detail, needs] = await Promise.all([this.readDetail(instanceId, project.id), this.readNeeds(instanceId, project.id)]);
    if (token !== this.detailToken || this.detail === null) return;
    this.detail = { project: detail.status === 'ready' ? detail.value.project : project, detail, needs };
  }

  /** Goes back from the detail to the results. */
  closeDetail(): void {
    this.detailToken += 1;
    this.detail = null;
  }

  private async load(): Promise<void> {
    const instanceId = this.instanceId;
    if (instanceId === null) return;
    const token = ++this.searchToken;
    this.results = { status: 'loading' };
    try {
      const results = await this.api.searchMods(instanceId, {
        text: this.text.trim(), order: this.order, offset: this.page * PAGE_SIZE, limit: PAGE_SIZE,
      });
      if (token === this.searchToken) this.results = { status: 'ready', results };
    } catch (failure) {
      if (token === this.searchToken) this.results = { status: 'failed', error: toApiError(failure) };
    }
  }

  private async readDetail(instanceId: string, projectId: string): Promise<NonNullable<DetailState['detail']>> {
    try {
      return { status: 'ready', value: await this.api.getMod(instanceId, projectId) };
    } catch (failure) {
      return { status: 'failed', error: toApiError(failure) };
    }
  }

  // What a mod needs is only known by planning it; a failure just leaves the section out.
  private async readNeeds(instanceId: string, projectId: string): Promise<readonly ModRefDto[] | null> {
    try {
      const plan = await this.api.planModInstall(instanceId, { kind: 'projects', project_ids: [projectId] });
      return plan.entries.filter((entry) => entry.reason === 'dependency').map((entry) => ({ id: entry.project.id, title: entry.project.title }));
    } catch {
      return null;
    }
  }

  private drainIcons(): void {
    while (this.iconsInFlight < ICON_CONCURRENCY) {
      const projectId = this.iconQueue.shift();
      if (projectId === undefined) return;
      this.iconsInFlight += 1;
      void this.fetchIcon(projectId);
    }
  }

  private async fetchIcon(projectId: string): Promise<void> {
    try {
      const src = await this.api.getModIcon(projectId);
      this.icons = { ...this.icons, [projectId]: { status: 'ready', src } };
    } catch {
      // No icon, or it did not come: the placeholder stays and nothing is retried in the background.
      this.icons = { ...this.icons, [projectId]: { status: 'none' } };
    } finally {
      this.iconsInFlight -= 1;
      this.drainIcons();
    }
  }
}
