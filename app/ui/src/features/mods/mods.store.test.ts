import { describe, expect, it, vi } from 'vitest';

import { ApiError, type InstanceDto, type RecipeDto } from '../../lib/api';
import type { InstalledModsStore } from './installed-mods.store.svelte';
import type { InstallTrayStore } from './install-tray.store.svelte';
import type { ModSearchStore } from './mod-search.store.svelte';
import { ModsStore } from './mods.store.svelte';

function instance(id: string, loader: InstanceDto['loader']): InstanceDto {
  return {
    id, name: id, version: '1.20.1', loader, loader_version: loader === 'vanilla' ? null : '0.20.1', memory_mb: 2048,
    jvm_arguments: [], display: { mode: 'game_default' }, created_at: 0, last_played: null,
  };
}

const RECIPES: RecipeDto[] = [
  {
    id: 'shaders', name: { es: 'Shaders', en: 'Shaders' }, description: { es: '', en: '' },
    mods: [{ slug: 'iris', reason: { es: '', en: '' } }, { slug: 'sodium', reason: { es: '', en: '' } }],
  },
];

function setup(instances: InstanceDto[], isBusy = false) {
  const parts = {
    search: { setInstance: vi.fn(), ensureLoaded: vi.fn(), closeDetail: vi.fn() },
    tray: { setInstance: vi.fn(), isBusy: vi.fn(() => isBusy) },
    installed: { setInstance: vi.fn(async () => {}), load: vi.fn(async () => {}) },
  };
  const onCreateWithMods = vi.fn();
  const store = new ModsStore(
    () => instances,
    parts as unknown as { search: ModSearchStore; tray: InstallTrayStore; installed: InstalledModsStore },
    onCreateWithMods,
    { listRecipes: async () => RECIPES },
  );
  return { store, parts, onCreateWithMods };
}

describe('ModsStore: the instance', () => {
  it('prefers the one it is asked for, then the first with a loader, then the first', () => {
    const list = [instance('plain', 'vanilla'), instance('fab', 'fabric')];
    const a = setup(list);
    a.store.ensureInstance('plain');
    expect(a.store.instanceId).toBe('plain');
    const b = setup(list);
    b.store.ensureInstance(null);
    expect(b.store.instanceId).toBe('fab');
    const c = setup([instance('plain', 'vanilla')]);
    c.store.ensureInstance(null);
    expect(c.store.instanceId).toBe('plain');
  });

  it('keeps the instance it had when asked again', () => {
    const { store } = setup([instance('plain', 'vanilla'), instance('fab', 'fabric')]);
    store.ensureInstance('plain');
    store.ensureInstance('fab');
    expect(store.instanceId).toBe('plain');
  });

  it('points the other stores at an instance with a loader and at nothing for a plain one', () => {
    const { store, parts } = setup([instance('plain', 'vanilla'), instance('fab', 'fabric')]);
    store.selectInstance('fab');
    expect(parts.search.setInstance).toHaveBeenLastCalledWith('fab');
    expect(parts.tray.setInstance).toHaveBeenLastCalledWith('fab');
    expect(parts.installed.setInstance).toHaveBeenLastCalledWith('fab');
    store.selectInstance('plain');
    expect(parts.search.setInstance).toHaveBeenLastCalledWith(null);
    expect(store.needsLoader).toBe(true);
  });

  it('waits for the library to know a new instance before pointing at it', () => {
    const list: InstanceDto[] = [];
    const { store, parts } = setup(list);
    store.openFor('new', 'recipes');
    expect(parts.search.setInstance).not.toHaveBeenCalled();
    list.push(instance('new', 'fabric'));
    store.ensureInstance(null);
    expect(parts.search.setInstance).toHaveBeenCalledWith('new');
  });

  it('does not change the instance while mods are being installed in it', () => {
    const { store } = setup([instance('a', 'fabric'), instance('b', 'fabric')], true);
    store.ensureInstance('a');
    store.selectInstance('b');
    expect(store.instanceId).toBe('a');
    expect(store.isLocked).toBe(true);
  });
});

describe('ModsStore: the screens and the recipes', () => {
  it('searches only when the search screen opens', () => {
    const { store, parts } = setup([instance('fab', 'fabric')]);
    store.setView('recipes');
    expect(parts.search.ensureLoaded).not.toHaveBeenCalled();
    store.setView('search');
    expect(parts.search.ensureLoaded).toHaveBeenCalledTimes(1);
    store.setView('installed');
    expect(parts.search.closeDetail).toHaveBeenCalled();
    expect(parts.installed.load).toHaveBeenCalledTimes(1);
  });

  it('reads the recipes once and knows the slugs of each', async () => {
    const { store } = setup([instance('fab', 'fabric')]);
    await store.loadRecipes();
    expect(store.recipeSlugs('shaders')).toEqual(['iris', 'sodium']);
    expect(store.recipeSlugs('unknown')).toEqual([]);
  });

  it('shows the error when the recipes cannot be read', async () => {
    const parts = { search: {}, tray: {}, installed: {} } as unknown as ConstructorParameters<typeof ModsStore>[1];
    const store = new ModsStore(() => [], parts, () => {}, { listRecipes: async () => { throw new ApiError('mods.unknown_recipe'); } });
    await store.loadRecipes();
    expect(store.recipes).toMatchObject({ status: 'failed', error: { code: 'mods.unknown_recipe' } });
  });

  it('offers to create an instance with mods', () => {
    const { store, onCreateWithMods } = setup([instance('plain', 'vanilla')]);
    store.createWithMods();
    expect(onCreateWithMods).toHaveBeenCalledTimes(1);
  });
});
