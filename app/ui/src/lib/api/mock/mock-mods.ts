/**
 * The simulated commands of mods: search, plans, installs, updates and removals over the sample
 * catalog, with the same error codes the core reports (see `app/src-tauri/README.md`).
 * Development only; never in a production build.
 */
import type { Commands } from '../contract';
import type { InstalledModDto } from '../generated/InstalledModDto';
import type { InstalledModEntryDto } from '../generated/InstalledModEntryDto';
import type { InstanceDto } from '../generated/InstanceDto';
import type { InstanceModsDto } from '../generated/InstanceModsDto';
import type { ModInstallReportDto } from '../generated/ModInstallReportDto';
import type { ModPlanDto } from '../generated/ModPlanDto';
import type { ModPlanEntryDto } from '../generated/ModPlanEntryDto';
import type { ModRefDto } from '../generated/ModRefDto';
import type { ModRemovalPlanDto } from '../generated/ModRemovalPlanDto';
import type { ModSelectionDto } from '../generated/ModSelectionDto';
import type { ModSkippedDto } from '../generated/ModSkippedDto';
import type { UiError } from '../generated/UiError';
import { MOCK_MODS, MOCK_RECIPES, type MockMod } from './mock-mod-catalog';
import { uiError as error } from './mock-rules';
import type { MockOperations } from './mock-runs';

/** The longest list a request may name, like the core. */
const MAX_REQUESTED = 64;
const PREVIOUS_VERSION = '0.9.0';
const ICON_COLORS = ['#C8202A', '#3E6FA3', '#5B8A4E', '#B07A2A', '#7E5BA3', '#3E8A6B'];

/** What the simulated mods need from the simulated core. */
export interface ModsHost {
  instance(id: string): InstanceDto;
  ensureIdle(id: string): void;
  readonly operations: MockOperations;
  takeFailure(): UiError | undefined;
}

type Request = Readonly<{ keys: readonly string[]; chosen: ReadonlySet<string> }>;

const ref = (mod: MockMod): ModRefDto => ({ id: mod.project.id, title: mod.project.title });

/** Mods installed per instance and every command that reads or changes them. */
export class MockMods {
  private readonly installed = new Map<string, InstalledModEntryDto[]>();
  private readonly external = new Map<string, InstanceModsDto['external']>();

  constructor(private readonly host: ModsHost) {}

  /** Starts an instance with mods already installed, as if the player had used the app before. */
  seed(instanceId: string): void {
    const make = (slug: string, reason: InstalledModDto['reason'], version: string): InstalledModEntryDto => {
      const mod = this.find(slug) as MockMod;
      const requires = mod.requires.map((needed) => `id-${needed}`);
      return {
        installed: {
          project_id: mod.project.id, slug, title: mod.project.title, version_number: version,
          file_name: `${slug}-${version}.jar`, size: mod.size, reason, requires,
        },
        is_present: true,
      };
    };
    this.installed.set(instanceId, [make('fabric-api', 'dependency', '1.0.0'), make('sodium', 'chosen', PREVIOUS_VERSION), make('lithium', 'chosen', '1.0.0'), make('modmenu', 'chosen', '1.0.0')]);
    this.external.set(instanceId, [{ name: 'mi-mod-casero.jar', size: 350_000 }]);
  }

  /** The handlers of the commands that answer at once. */
  handlers(): Pick<
    { [C in keyof Commands]: (args: Commands[C]['args']) => Commands[C]['result'] },
    | 'search_mods' | 'get_mod' | 'get_mod_icon' | 'list_recipes' | 'plan_mod_install' | 'plan_mod_updates'
    | 'list_instance_mods' | 'plan_mod_removal' | 'remove_mods'
  > {
    return {
      search_mods: ({ instance_id, query }) => this.search(instance_id, query),
      get_mod: ({ instance_id, project_id }) => this.detail(instance_id, project_id),
      get_mod_icon: ({ project_id }) => this.icon(project_id),
      list_recipes: () => [...MOCK_RECIPES],
      plan_mod_install: ({ instance_id, selection }) => this.planInstall(instance_id, selection),
      plan_mod_updates: ({ instance_id, project_ids }) => this.planUpdates(instance_id, project_ids),
      list_instance_mods: ({ instance_id }) => this.list(instance_id),
      plan_mod_removal: ({ instance_id, project_ids }) => this.planRemoval(instance_id, project_ids),
      remove_mods: ({ instance_id, project_ids, remove_orphans }) => this.remove(instance_id, project_ids, remove_orphans),
    };
  }

  /** Starts the operation of `install_mods`; the files appear when it completes. */
  startInstall(instanceId: string, selection: ModSelectionDto): string {
    return this.startOperation(instanceId, this.planInstall(instanceId, selection));
  }

  /** Starts the operation of `update_mods`. */
  startUpdate(instanceId: string, projectIds: string[] | null): string {
    return this.startOperation(instanceId, this.planUpdates(instanceId, projectIds));
  }

  /** Forgets everything about an instance that was deleted. */
  forget(instanceId: string): void {
    this.installed.delete(instanceId);
    this.external.delete(instanceId);
  }

  private startOperation(instanceId: string, plan: ModPlanDto): string {
    this.host.ensureIdle(instanceId);
    if (plan.entries.every((entry) => entry.action.kind === 'keep')) {
      throw error('mods.nothing_to_install');
    }
    const changes = plan.entries.filter((entry) => entry.action.kind !== 'keep');
    const report: ModInstallReportDto = {
      mods: plan.entries.map((entry) => ({
        project_id: entry.project.id, title: entry.project.title, version_number: entry.version.number,
        was_downloaded: entry.action.kind !== 'keep',
      })),
      skipped: plan.skipped,
      downloaded_bytes: plan.download_bytes,
    };
    const stages = [
      { stage: 'resolving_mods' as const, files: 0, bytes: 0 },
      { stage: 'downloading_mods' as const, files: changes.length, bytes: plan.download_bytes },
    ];
    return this.host.operations.start(
      instanceId,
      { kind: 'install', isInstalled: false, failure: this.host.takeFailure(), stages, report },
      () => this.apply(instanceId, plan),
    );
  }

  private apply(instanceId: string, plan: ModPlanDto): void {
    const entries = this.installed.get(instanceId) ?? [];
    for (const planned of plan.entries) {
      if (planned.action.kind === 'keep') continue;
      const mod = this.find(planned.project.slug) as MockMod;
      const requires = mod.requires.map((needed) => `id-${needed}`);
      const next: InstalledModEntryDto = {
        installed: {
          project_id: mod.project.id, slug: mod.project.slug, title: mod.project.title,
          version_number: planned.version.number, file_name: `${mod.project.slug}-${planned.version.number}.jar`,
          size: planned.version.size, reason: planned.reason, requires,
        },
        is_present: true,
      };
      const index = entries.findIndex((entry) => entry.installed.project_id === mod.project.id);
      if (index >= 0) entries[index] = next;
      else entries.push(next);
    }
    this.installed.set(instanceId, entries);
  }

  private modded(instanceId: string): InstanceDto {
    const instance = this.host.instance(instanceId);
    if (instance.loader === 'vanilla') throw error('mods.instance_without_loader');
    return instance;
  }

  private find(key: string): MockMod | undefined {
    return MOCK_MODS.find((mod) => mod.project.id === key || mod.project.slug === key);
  }

  private installedOf(instanceId: string): InstalledModEntryDto[] {
    return this.installed.get(instanceId) ?? [];
  }

  private search(instanceId: string, query: Commands['search_mods']['args']['query']) {
    const instance = this.modded(instanceId);
    const text = query.text.trim().toLowerCase();
    const matches = MOCK_MODS.filter((mod) => mod.supports(instance.version)).filter(
      (mod) => text === '' || `${mod.project.title} ${mod.project.slug} ${mod.project.description}`.toLowerCase().includes(text),
    );
    const sorted = query.order === 'newest' ? [...matches].reverse() : query.order === 'relevance' ? matches : [...matches].sort((a, b) => b.project.downloads - a.project.downloads);
    const page = sorted.slice(query.offset, query.offset + Math.min(query.limit, 50)).map((mod) => mod.project);
    const present = new Set(this.installedOf(instanceId).map((entry) => entry.installed.project_id));
    return { hits: page, total: sorted.length, offset: query.offset, installed: page.filter((p) => present.has(p.id)).map((p) => p.id) };
  }

  private detail(instanceId: string, key: string) {
    const instance = this.modded(instanceId);
    const mod = this.find(key);
    if (!mod) throw error('mods.unknown_project', { project: key });
    const entry = this.installedOf(instanceId).find((item) => item.installed.project_id === mod.project.id);
    return {
      project: mod.project,
      version: mod.supports(instance.version) ? { id: `v-${mod.project.slug}`, number: mod.latest, channel: 'release' as const, size: mod.size } : null,
      installed: entry?.installed ?? null,
    };
  }

  private icon(key: string): string {
    const mod = this.find(key);
    if (!mod) throw error('mods.unknown_project', { project: key });
    if (!mod.project.has_icon) throw error('mods.no_icon');
    const color = ICON_COLORS[mod.project.title.length % ICON_COLORS.length];
    const letter = mod.project.title.replace(/[^A-Za-z0-9]/g, '').charAt(0).toUpperCase();
    const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><rect width="64" height="64" rx="10" fill="${color}"/><text x="32" y="44" font-size="34" font-family="sans-serif" font-weight="700" text-anchor="middle" fill="#E9E3D9">${letter}</text></svg>`;
    return `data:image/svg+xml;base64,${btoa(svg)}`;
  }

  private planInstall(instanceId: string, selection: ModSelectionDto): ModPlanDto {
    this.modded(instanceId);
    if (selection.kind === 'recipe') {
      const recipe = MOCK_RECIPES.find((candidate) => candidate.id === selection.recipe_id);
      if (!recipe) throw error('mods.unknown_recipe', { recipe: selection.recipe_id });
      return this.plan(instanceId, { keys: recipe.mods.map((entry) => entry.slug), chosen: new Set(recipe.mods.map((entry) => entry.slug)) });
    }
    if (selection.project_ids.length === 0) throw error('mods.nothing_to_install');
    if (selection.project_ids.length > MAX_REQUESTED) throw error('mods.too_many_requested', { max: String(MAX_REQUESTED) });
    return this.plan(instanceId, { keys: selection.project_ids, chosen: new Set(selection.project_ids) });
  }

  private planUpdates(instanceId: string, projectIds: string[] | null): ModPlanDto {
    this.modded(instanceId);
    const wanted = this.installedOf(instanceId).filter((entry) => projectIds === null || projectIds.includes(entry.installed.project_id));
    const keys = wanted.map((entry) => entry.installed.slug);
    const chosen = new Set(wanted.filter((entry) => entry.installed.reason === 'chosen').map((entry) => entry.installed.slug));
    return this.plan(instanceId, { keys, chosen });
  }

  private plan(instanceId: string, request: Request): ModPlanDto {
    const instance = this.host.instance(instanceId);
    const entries: ModPlanEntryDto[] = [];
    const skipped: ModSkippedDto[] = [];
    const installed = this.installedOf(instanceId);
    const queued = (slug: string) => entries.some((entry) => entry.project.slug === slug);
    for (const key of request.keys) {
      const mod = this.find(key);
      if (!mod) { skipped.push({ project_id: key, title: null, reason: { kind: 'not_found' } }); continue; }
      if (!mod.supports(instance.version)) { skipped.push({ project_id: key, title: mod.project.title, reason: { kind: 'no_compatible_version' } }); continue; }
      const clash = this.conflictOf(mod, entries, installed);
      if (clash) { skipped.push({ project_id: key, title: mod.project.title, reason: { kind: 'conflict', with: clash } }); continue; }
      const missing = this.missingDependency(mod, instance.version);
      if (missing) { skipped.push({ project_id: key, title: mod.project.title, reason: { kind: 'missing_dependency', dependency: missing } }); continue; }
      for (const [needed, parent] of this.chain(mod)) {
        if (queued(needed.project.slug)) continue;
        entries.push(this.entryOf(needed, parent, request, installed));
      }
    }
    const download = entries.filter((entry) => entry.action.kind !== 'keep').reduce((sum, entry) => sum + entry.version.size, 0);
    return { entries, skipped, download_bytes: download, has_downloads: download > 0 };
  }

  private entryOf(mod: MockMod, parent: MockMod | null, request: Request, installed: InstalledModEntryDto[]): ModPlanEntryDto {
    const current = installed.find((entry) => entry.installed.project_id === mod.project.id)?.installed;
    const action: ModPlanEntryDto['action'] =
      current === undefined ? { kind: 'install' } : current.version_number === mod.latest ? { kind: 'keep' } : { kind: 'replace', replaces: `v-${mod.project.slug}-${current.version_number}` };
    return {
      project: mod.project,
      version: { id: `v-${mod.project.slug}`, number: mod.latest, channel: 'release', size: mod.size },
      reason: request.chosen.has(mod.project.slug) || request.chosen.has(mod.project.id) ? 'chosen' : 'dependency',
      required_by: parent ? [ref(parent)] : [],
      action,
    };
  }

  /** The mod followed by everything it needs, each with the one that needs it. */
  private chain(mod: MockMod, parent: MockMod | null = null): Array<[MockMod, MockMod | null]> {
    const needed = mod.requires.flatMap((slug) => this.chain(this.find(slug) as MockMod, mod));
    return [[mod, parent], ...needed];
  }

  private missingDependency(mod: MockMod, version: string): string | undefined {
    return mod.requires.map((slug) => this.find(slug) as MockMod).find((needed) => !needed.supports(version))?.project.title;
  }

  private conflictOf(mod: MockMod, planned: ModPlanEntryDto[], installed: InstalledModEntryDto[]): string | undefined {
    const present = [...planned.map((entry) => entry.project.slug), ...installed.map((entry) => entry.installed.slug)];
    const other = present.map((slug) => this.find(slug)).find((candidate) => candidate && (mod.conflictsWith.includes(candidate.project.slug) || candidate.conflictsWith.includes(mod.project.slug)));
    return other?.project.title;
  }

  private list(instanceId: string): InstanceModsDto {
    this.modded(instanceId);
    return { installed: this.installedOf(instanceId).map((entry) => ({ ...entry, installed: { ...entry.installed } })), external: [...(this.external.get(instanceId) ?? [])] };
  }

  private planRemoval(instanceId: string, projectIds: string[]): ModRemovalPlanDto {
    this.modded(instanceId);
    const installed = this.installedOf(instanceId);
    const requested = installed.filter((entry) => projectIds.includes(entry.installed.project_id));
    if (requested.length === 0) throw error('mods.nothing_to_remove');
    const staying = installed.filter((entry) => !projectIds.includes(entry.installed.project_id));
    const blocked = requested
      .map((entry) => ({
        project: { id: entry.installed.project_id, title: entry.installed.title },
        dependents: staying.filter((other) => other.installed.requires.includes(entry.installed.project_id)).map((other) => ({ id: other.installed.project_id, title: other.installed.title })),
      }))
      .filter((item) => item.dependents.length > 0);
    const orphans = staying
      .filter((entry) => entry.installed.reason === 'dependency')
      .filter((entry) => requested.some((gone) => gone.installed.requires.includes(entry.installed.project_id)))
      .filter((entry) => !staying.some((other) => other.installed.requires.includes(entry.installed.project_id)))
      .map((entry) => ({ id: entry.installed.project_id, title: entry.installed.title }));
    return {
      requested: requested.map((entry) => ({ id: entry.installed.project_id, title: entry.installed.title })),
      blocked, orphans, is_allowed: blocked.length === 0,
    };
  }

  private remove(instanceId: string, projectIds: string[], removeOrphans: boolean) {
    this.host.ensureIdle(instanceId);
    const plan = this.planRemoval(instanceId, projectIds);
    if (!plan.is_allowed) throw error('mods.removal_blocked');
    const gone = new Set([...plan.requested.map((item) => item.id), ...(removeOrphans ? plan.orphans.map((item) => item.id) : [])]);
    this.installed.set(instanceId, this.installedOf(instanceId).filter((entry) => !gone.has(entry.installed.project_id)));
    return { removed: [...gone] };
  }
}
