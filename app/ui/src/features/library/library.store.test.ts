import { describe, expect, it } from 'vitest';

import { ApiError, type InstanceEntryDto } from '../../lib/api';
import { LibraryStore } from './library.store.svelte';

function entry(id: string): InstanceEntryDto {
  return {
    status: 'ok',
    instance: { id, name: id, version: '1.21.4', loader: 'vanilla', loader_version: null, memory_mb: 2048, jvm_arguments: [], display: { mode: 'game_default' }, created_at: 0, last_played: null },
  };
}

describe('LibraryStore', () => {
  it('lists the instances that can be read and leaves out the damaged ones', async () => {
    const broken: InstanceEntryDto = { status: 'broken', id: 'x', error: { code: 'instance.corrupt', params: {} } };
    const store = new LibraryStore({ listInstances: async () => [entry('a'), broken, entry('b')] });
    await store.load();
    expect(store.instances.map((instance) => instance.id)).toEqual(['a', 'b']);
  });

  it('starts loading, then selects the first instance', async () => {
    const store = new LibraryStore({ listInstances: async () => [entry('a'), entry('b')] });
    expect(store.state.status).toBe('loading');
    await store.load();
    expect(store.state.status).toBe('ready');
    expect(store.selectedId).toBe('a');
    expect(store.selected).toBeDefined();
  });

  it('is ready and selects nothing when there are no instances', async () => {
    const store = new LibraryStore({ listInstances: async () => [] });
    await store.load();
    expect(store.state).toEqual({ status: 'ready', entries: [] });
    expect(store.selectedId).toBeNull();
  });

  it('keeps the error of a failed read and recovers on retry', async () => {
    let attempts = 0;
    const store = new LibraryStore({
      listInstances: async () => {
        attempts += 1;
        if (attempts === 1) throw new ApiError('storage.failed');
        return [entry('a')];
      },
    });
    await store.load();
    expect(store.state).toMatchObject({ status: 'failed', error: { code: 'storage.failed' } });
    await store.load();
    expect(store.state.status).toBe('ready');
  });

  it('selects the new instance after a refresh', async () => {
    let entries = [entry('a')];
    const store = new LibraryStore({ listInstances: async () => entries });
    await store.load();
    entries = [entry('a'), entry('b')];
    await store.refresh('b');
    expect(store.selectedId).toBe('b');
  });

  it('moves the selection when the selected instance was deleted', async () => {
    let entries = [entry('a'), entry('b')];
    const store = new LibraryStore({ listInstances: async () => entries });
    await store.load();
    store.select('b');
    entries = [entry('a')];
    await store.refresh();
    expect(store.selectedId).toBe('a');
  });
});
