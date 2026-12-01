import { describe, expect, it } from 'vitest';

import type { UiError } from '../generated/UiError';
import { MockEvents, MockFailures } from './mock-backend';
import { MockCore } from './mock-core';

const SURVIVAL = '3f9a0c1d2e4b5a69'; // plain 1.20.1
const PERFORMANCE = '5c0ffee5deadbeef'; // Fabric 1.20.1 with Fabric API, Sodium (old), Lithium and Mod Menu installed

function newCore(): MockCore {
  return new MockCore(new MockEvents(), new MockFailures());
}

function failureOf(action: () => unknown): UiError | undefined {
  try {
    action();
  } catch (failure) {
    return failure as UiError;
  }
  return undefined;
}

describe('the simulated mods: what only a Fabric instance can do', () => {
  it('refuses every mods command on a plain instance, like the core', () => {
    const core = newCore();
    const query = { text: '', order: 'relevance' as const, offset: 0, limit: 10 };
    expect(failureOf(() => core.run('search_mods', { instance_id: SURVIVAL, query }))?.code).toBe('mods.instance_without_loader');
    expect(failureOf(() => core.run('list_instance_mods', { instance_id: SURVIVAL }))?.code).toBe('mods.instance_without_loader');
    expect(failureOf(() => core.run('plan_mod_install', { instance_id: SURVIVAL, selection: { kind: 'recipe', recipe_id: 'shaders' } }))?.code).toBe('mods.instance_without_loader');
  });

  it('creates an instance with a loader only for versions that have one', () => {
    const core = newCore();
    const request = { name: 'Mods', version: '1.7.10', loader: 'auto' as const, memory_mb: null };
    expect(failureOf(() => core.run('create_instance', { request }))).toMatchObject({ code: 'loader.unsupported_version', params: { game: '1.7.10' } });
    const created = core.run('create_instance', { request: { ...request, version: '1.20.1' } });
    expect(created).toMatchObject({ loader: 'fabric', loader_version: '0.20.1' });
  });

  it('lists the loaders of a version', () => {
    const core = newCore();
    expect(core.run('list_loaders', { version: '1.20.1' })).toEqual([{ loader: 'fabric', recommended_version: '0.20.1' }]);
    expect(core.run('list_loaders', { version: '1.12.2' })).toEqual([]);
  });
});

describe('the simulated mods: plans', () => {
  it('adds what a mod needs as a dependency that says who needs it', () => {
    const core = newCore();
    const plan = core.run('plan_mod_install', { instance_id: PERFORMANCE, selection: { kind: 'projects', project_ids: ['iris'] } });
    const iris = plan.entries.find((entry) => entry.project.slug === 'iris');
    const sodium = plan.entries.find((entry) => entry.project.slug === 'sodium');
    expect(iris).toMatchObject({ reason: 'chosen', action: { kind: 'install' } });
    expect(sodium).toMatchObject({ reason: 'dependency', required_by: [{ title: 'Iris Shaders' }], action: { kind: 'replace' } });
    expect(plan.has_downloads).toBe(true);
  });

  it('reports a mod without a version for the instance as a warning and keeps the rest', () => {
    const core = newCore();
    const plan = core.run('plan_mod_install', { instance_id: PERFORMANCE, selection: { kind: 'projects', project_ids: ['new-shiny', 'jade'] } });
    expect(plan.skipped).toEqual([{ project_id: 'new-shiny', title: 'New Shiny', reason: { kind: 'no_compatible_version' } }]);
    expect(plan.entries.map((entry) => entry.project.slug)).toContain('jade');
  });

  it('shows a conflict instead of installing quietly', () => {
    const core = newCore();
    const plan = core.run('plan_mod_install', { instance_id: PERFORMANCE, selection: { kind: 'projects', project_ids: ['old-shaders', 'iris'] } });
    expect(plan.skipped.map((item) => item.reason.kind)).toContain('conflict');
  });

  it('knows the recipes and refuses an unknown one', () => {
    const core = newCore();
    expect(core.run('list_recipes', {}).map((recipe) => recipe.id)).toEqual(['smooth-performance', 'shaders', 'minimap', 'quality-of-life']);
    const error = failureOf(() => core.run('plan_mod_install', { instance_id: PERFORMANCE, selection: { kind: 'recipe', recipe_id: 'nope' } }));
    expect(error).toMatchObject({ code: 'mods.unknown_recipe', params: { recipe: 'nope' } });
  });

  it('plans the update of what is installed and keeps what is up to date', () => {
    const core = newCore();
    const plan = core.run('plan_mod_updates', { instance_id: PERFORMANCE, project_ids: null });
    const byTitle = Object.fromEntries(plan.entries.map((entry) => [entry.project.title, entry.action.kind]));
    expect(byTitle).toEqual({ 'Fabric API': 'keep', Sodium: 'replace', Lithium: 'keep', 'Mod Menu': 'keep' });
  });
});

describe('the simulated mods: removal', () => {
  it('blocks removing a mod that another needs and says who', () => {
    const core = newCore();
    const plan = core.run('plan_mod_removal', { instance_id: PERFORMANCE, project_ids: ['id-fabric-api'] });
    expect(plan.is_allowed).toBe(false);
    expect(failureOf(() => core.run('remove_mods', { instance_id: PERFORMANCE, project_ids: ['id-fabric-api'], remove_orphans: false }))?.code).toBe('mods.removal_blocked');
  });

  it('offers the dependencies nobody needs any more and removes them only when asked', () => {
    const core = newCore();
    const plan = core.run('plan_mod_removal', { instance_id: PERFORMANCE, project_ids: ['id-modmenu'] });
    expect(plan).toMatchObject({ is_allowed: true, orphans: [{ id: 'id-fabric-api' }] });
    const kept = core.run('remove_mods', { instance_id: PERFORMANCE, project_ids: ['id-modmenu'], remove_orphans: false });
    expect(kept.removed).toEqual(['id-modmenu']);
    expect(core.run('list_instance_mods', { instance_id: PERFORMANCE }).installed.map((entry) => entry.installed.slug)).toContain('fabric-api');
    const other = newCore();
    const withOrphans = other.run('remove_mods', { instance_id: PERFORMANCE, project_ids: ['id-modmenu'], remove_orphans: true });
    expect(withOrphans.removed).toEqual(['id-modmenu', 'id-fabric-api']);
  });

  it('shows the jars the player added by hand next to the installed ones', () => {
    const core = newCore();
    expect(core.run('list_instance_mods', { instance_id: PERFORMANCE }).external).toEqual([{ name: 'mi-mod-casero.jar', size: 350_000 }]);
  });
});

describe('the simulated mods: search and icons', () => {
  it('filters by text, pages and marks what is installed', () => {
    const core = newCore();
    const first = core.run('search_mods', { instance_id: PERFORMANCE, query: { text: '', order: 'downloads', offset: 0, limit: 20 } });
    expect(first.hits).toHaveLength(20);
    expect(first.total).toBeGreaterThan(20);
    expect(first.installed).toContain('id-sodium');
    const text = core.run('search_mods', { instance_id: PERFORMANCE, query: { text: 'sodium', order: 'relevance', offset: 0, limit: 20 } });
    expect(text.hits.map((hit) => hit.slug)).toEqual(['sodium']);
  });

  it('does not offer mods without a file for the version', () => {
    const core = newCore();
    const results = core.run('search_mods', { instance_id: PERFORMANCE, query: { text: 'shiny', order: 'relevance', offset: 0, limit: 20 } });
    expect(results.total).toBe(0);
  });

  it('answers an icon as a data URL, and says so when a mod has none', () => {
    const core = newCore();
    expect(core.run('get_mod_icon', { project_id: 'sodium' })).toMatch(/^data:image\/svg\+xml;base64,/);
    expect(failureOf(() => core.run('get_mod_icon', { project_id: 'appleskin' }))?.code).toBe('mods.no_icon');
    expect(failureOf(() => core.run('get_mod', { instance_id: PERFORMANCE, project_id: 'nope' }))).toMatchObject({ code: 'mods.unknown_project', params: { project: 'nope' } });
  });
});
