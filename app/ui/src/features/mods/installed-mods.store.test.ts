import { describe, expect, it, vi } from 'vitest';

import { ApiError, type InstanceModsDto, type ModRemovalPlanDto } from '../../lib/api';
import { InstalledModsStore, type InstalledApi } from './installed-mods.store.svelte';

const INSTANCE = '5c0ffee5deadbeef';

const MODS: InstanceModsDto = {
  installed: [
    { installed: { project_id: 'sodium', slug: 'sodium', title: 'Sodium', version_number: '1', file_name: 's.jar', size: 1, reason: 'dependency', requires: [] }, is_present: true },
    { installed: { project_id: 'iris', slug: 'iris', title: 'Iris', version_number: '1', file_name: 'i.jar', size: 1, reason: 'chosen', requires: ['sodium'] }, is_present: true },
  ],
  external: [{ name: 'casero.jar', size: 10 }],
};

const ALLOWED: ModRemovalPlanDto = { requested: [{ id: 'iris', title: 'Iris' }], blocked: [], orphans: [{ id: 'sodium', title: 'Sodium' }], is_allowed: true };
const BLOCKED: ModRemovalPlanDto = {
  requested: [{ id: 'sodium', title: 'Sodium' }],
  blocked: [{ project: { id: 'sodium', title: 'Sodium' }, dependents: [{ id: 'iris', title: 'Iris' }] }],
  orphans: [], is_allowed: false,
};

function setup(overrides: Partial<InstalledApi> = {}) {
  const api: InstalledApi = {
    listInstanceMods: vi.fn(async () => MODS),
    planModRemoval: vi.fn(async (_instance, ids) => (ids.includes('iris') ? ALLOWED : BLOCKED)),
    removeMods: vi.fn(async () => ({ removed: ['iris'] })),
    ...overrides,
  };
  const onChanged = vi.fn();
  const store = new InstalledModsStore(onChanged, api);
  return { store, api, onChanged };
}

describe('InstalledModsStore: the list', () => {
  it('reads the mods of the instance and counts the ones added by hand', async () => {
    const { store } = setup();
    await store.setInstance(INSTANCE);
    expect(store.state).toMatchObject({ status: 'ready', mods: MODS });
    expect(store.countOf(INSTANCE)).toBe(3);
  });

  it('shows the error when the list cannot be read', async () => {
    const { store } = setup({ listInstanceMods: vi.fn(async () => { throw new ApiError('mods.list_corrupt'); }) });
    await store.setInstance(INSTANCE);
    expect(store.state).toMatchObject({ status: 'failed', error: { code: 'mods.list_corrupt' } });
  });

  it('reads the count of each instance once and leaves unknown the ones that fail', async () => {
    const { store, api } = setup({
      listInstanceMods: vi.fn(async (id: string) => {
        if (id === 'broken') throw new ApiError('mods.list_corrupt');
        return MODS;
      }),
    });
    await store.loadCounts(['a', 'broken']);
    await store.loadCounts(['a']);
    expect(store.countOf('a')).toBe(3);
    expect(store.countOf('broken')).toBeUndefined();
    expect(api.listInstanceMods).toHaveBeenCalledTimes(2);
  });
});

describe('InstalledModsStore: removing', () => {
  it('asks the core first and removes nothing until the player confirms', async () => {
    const { store, api } = setup();
    await store.setInstance(INSTANCE);
    await store.askRemoval(['iris']);
    expect(store.removal).toMatchObject({ phase: 'asking', plan: ALLOWED, withOrphans: false });
    expect(api.removeMods).not.toHaveBeenCalled();
  });

  it('removes the leftover dependencies only when the player asked for it', async () => {
    const { store, api, onChanged } = setup();
    await store.setInstance(INSTANCE);
    await store.askRemoval(['iris']);
    store.setWithOrphans(true);
    await store.confirmRemoval();
    expect(api.removeMods).toHaveBeenCalledWith(INSTANCE, ['iris'], true);
    expect(store.removal).toBeNull();
    expect(onChanged).toHaveBeenCalledWith(INSTANCE);
  });

  it('keeps the leftover dependencies by default', async () => {
    const { store, api } = setup();
    await store.setInstance(INSTANCE);
    await store.askRemoval(['iris']);
    await store.confirmRemoval();
    expect(api.removeMods).toHaveBeenCalledWith(INSTANCE, ['iris'], false);
  });

  it('does not remove a mod that others still need, and shows who', async () => {
    const { store, api } = setup();
    await store.setInstance(INSTANCE);
    await store.askRemoval(['sodium']);
    expect(store.removal).toMatchObject({ phase: 'asking', plan: { is_allowed: false } });
    await store.confirmRemoval();
    expect(api.removeMods).not.toHaveBeenCalled();
  });

  it('adds whoever needs the mod to the removal and asks the core again', async () => {
    const { store, api } = setup();
    await store.setInstance(INSTANCE);
    await store.askRemoval(['sodium']);
    await store.includeDependents();
    expect(api.planModRemoval).toHaveBeenLastCalledWith(INSTANCE, ['sodium', 'iris']);
  });

  it('shows the error of the core and leaves the dialog open', async () => {
    const { store } = setup({ removeMods: vi.fn(async () => { throw new ApiError('mods.removal_blocked'); }) });
    await store.setInstance(INSTANCE);
    await store.askRemoval(['iris']);
    await store.confirmRemoval();
    expect(store.removal).toMatchObject({ phase: 'asking', error: { code: 'mods.removal_blocked' } });
  });

  it('shows the error when the plan cannot be made, and cancelling closes it', async () => {
    const { store } = setup({ planModRemoval: vi.fn(async () => { throw new ApiError('mods.nothing_to_remove'); }) });
    await store.setInstance(INSTANCE);
    await store.askRemoval(['x']);
    expect(store.removal).toMatchObject({ phase: 'failed', error: { code: 'mods.nothing_to_remove' } });
    store.cancelRemoval();
    expect(store.removal).toBeNull();
  });
});
