import { describe, expect, it, vi } from 'vitest';

import { ApiError } from '../../lib/api';
import { DeleteInstanceStore, type DeleteApi } from './delete-instance.store.svelte';

const TARGET = { id: 'abc', label: 'Survival' };

function setup(overrides: { api?: DeleteApi; isBlocked?: (id: string) => boolean } = {}) {
  const deleteInstance = vi.fn(async () => {});
  const onDeleted = vi.fn();
  const store = new DeleteInstanceStore(overrides.isBlocked ?? (() => false), onDeleted, overrides.api ?? { deleteInstance });
  return { store, deleteInstance, onDeleted };
}

describe('DeleteInstanceStore', () => {
  it('deletes only after confirming, and says the worlds are confirmed', async () => {
    const { store, deleteInstance, onDeleted } = setup();
    store.request(TARGET);
    expect(deleteInstance).not.toHaveBeenCalled();
    await store.confirm();
    expect(deleteInstance).toHaveBeenCalledWith('abc', { confirmDeletingWorlds: true });
    expect(store.target).toBeNull();
    expect(onDeleted).toHaveBeenCalledOnce();
  });

  it('deletes nothing when the player cancels', async () => {
    const { store, deleteInstance } = setup();
    store.request(TARGET);
    store.cancel();
    await store.confirm();
    expect(deleteInstance).not.toHaveBeenCalled();
    expect(store.target).toBeNull();
  });

  it('does not even open for an instance with a game or an installation in progress', () => {
    const { store } = setup({ isBlocked: () => true });
    store.request(TARGET);
    expect(store.target).toBeNull();
  });

  it('refuses to delete if the instance became busy while the dialog was open', async () => {
    let isBusy = false;
    const { store, deleteInstance } = setup({ isBlocked: () => isBusy });
    store.request(TARGET);
    isBusy = true;
    await store.confirm();
    expect(deleteInstance).not.toHaveBeenCalled();
    expect(store.error?.code).toBe('game.already_running');
    expect(store.target).toEqual(TARGET);
  });

  it('keeps the dialog open and shows the error when the core refuses', async () => {
    const { store, onDeleted } = setup({
      api: { deleteInstance: async () => { throw new ApiError('storage.failed'); } },
    });
    store.request(TARGET);
    await store.confirm();
    expect(store.error?.code).toBe('storage.failed');
    expect(store.target).toEqual(TARGET);
    expect(onDeleted).not.toHaveBeenCalled();
  });
});
