import { describe, expect, it, vi } from 'vitest';

import { ApiError, type InstanceDto, type VersionDto, type VersionKindDto } from '../../lib/api';
import { NewInstanceStore, type NewInstanceApi } from './new-instance.store.svelte';

const LIMITS = {
  default_memory_mb: 2048, min_memory_mb: 512, max_memory_mb: 16384, total_memory_mb: 32768,
  recommended_memory_mb: 2048, max_name_length: 32, max_jvm_arguments: 32,
  max_jvm_argument_length: 256, min_window_side: 320, max_window_side: 16384,
};

const VERSIONS: Record<VersionKindDto, VersionDto[]> = {
  release: [{ id: '1.21.4', kind: 'release' }, { id: '1.20.1', kind: 'release' }],
  snapshot: [{ id: '25w14a', kind: 'snapshot' }],
  old_beta: [{ id: 'b1.7.3', kind: 'old_beta' }],
  old_alpha: [{ id: 'a1.2.6', kind: 'old_alpha' }],
};

const CREATED: InstanceDto = {
  id: '0123456789abcdef', name: 'Mi mundo', version: '1.21.4', loader: 'vanilla', loader_version: null,
  memory_mb: 2048, jvm_arguments: [], display: { mode: 'game_default' }, created_at: 0, last_played: null,
};

function setup(overrides: Partial<NewInstanceApi> = {}) {
  const listVersions = vi.fn(async (kinds: readonly VersionKindDto[]) => kinds.flatMap((kind) => VERSIONS[kind]));
  const createInstance = vi.fn(async () => CREATED);
  const onCreated = vi.fn();
  const api: NewInstanceApi = { listVersions, getInstanceLimits: async () => LIMITS, createInstance, ...overrides };
  const store = new NewInstanceStore(() => 'Mi mundo', onCreated, api);
  return { store, listVersions, createInstance, onCreated };
}

describe('NewInstanceStore', () => {
  it('opens at the first step with the stable versions and the first one chosen', async () => {
    const { store } = setup();
    store.open();
    await vi.waitFor(() => expect(store.versions.status).toBe('ready'));
    expect(store.step).toBe(1);
    expect(store.name).toBe('Mi mundo');
    expect(store.selectedVersion).toBe('1.21.4');
    expect(store.limits).toEqual(LIMITS);
  });

  it('asks the core only for the channels of the filter', async () => {
    const { store, listVersions } = setup();
    store.open();
    await store.setFilter('old');
    expect(listVersions).toHaveBeenLastCalledWith(['old_beta', 'old_alpha']);
    expect(store.versions).toMatchObject({ status: 'ready' });
    expect(store.selectedVersion).toBe('b1.7.3');
  });

  it('does not ask again for a group it already has', async () => {
    const { store, listVersions } = setup();
    store.open();
    await store.setFilter('snapshots');
    await store.setFilter('stable');
    await store.setFilter('snapshots');
    expect(listVersions).toHaveBeenCalledTimes(2);
  });

  it('shows the error of a group that fails and loads it again on retry', async () => {
    let fails = true;
    const { store } = setup({
      listVersions: async () => {
        if (fails) throw new ApiError('catalog.unreachable');
        return VERSIONS.release;
      },
    });
    store.open();
    await vi.waitFor(() => expect(store.versions.status).toBe('failed'));
    expect(store.versions).toMatchObject({ error: { code: 'catalog.unreachable' } });
    fails = false;
    await store.loadVersions('stable', true);
    expect(store.versions.status).toBe('ready');
  });

  it('does not leave the version step without a version', async () => {
    const { store } = setup({ listVersions: async () => [] });
    store.open();
    await vi.waitFor(() => expect(store.versions.status).toBe('ready'));
    await store.advance();
    expect(store.step).toBe(2);
    expect(store.canContinue).toBe(false);
    await store.advance();
    expect(store.step).toBe(2);
  });

  it('starts with the memory recommended for the computer', async () => {
    const { store } = setup();
    store.open();
    await vi.waitFor(() => expect(store.memoryText).toBe(String(LIMITS.recommended_memory_mb)));
    store.close();
    store.open();
    expect(store.memoryText).toBe(String(LIMITS.recommended_memory_mb));
  });

  it('does not overwrite memory the player typed before the limits arrived', async () => {
    const { store } = setup();
    store.open();
    store.memoryText = '3000';
    await vi.waitFor(() => expect(store.limits).not.toBeNull());
    expect(store.memoryText).toBe('3000');
  });

  it('creates the instance on the last step with the recommended memory when none is typed', async () => {
    const { store, createInstance, onCreated } = setup();
    store.open();
    await vi.waitFor(() => expect(store.selectedVersion).not.toBeNull());
    await vi.waitFor(() => expect(store.memoryText).not.toBe(''));
    store.memoryText = '';
    await store.advance();
    await store.advance();
    expect(store.step).toBe(3);
    await store.advance();
    expect(createInstance).toHaveBeenCalledWith({ name: 'Mi mundo', version: '1.21.4', loader: 'vanilla', memory_mb: null });
    expect(onCreated).toHaveBeenCalledWith(CREATED);
    expect(store.isOpen).toBe(false);
  });

  it('sends the memory the player typed', async () => {
    const { store, createInstance } = setup();
    store.open();
    await vi.waitFor(() => expect(store.selectedVersion).not.toBeNull());
    store.memoryText = ' 4096 ';
    await store.submit();
    expect(createInstance).toHaveBeenCalledWith(expect.objectContaining({ memory_mb: 4096 }));
  });

  it('does not turn memory that is not a number into the recommended one', async () => {
    for (const typed of ['mucha', '8 GB', '2,5', '-1', '1e3']) {
      const { store, createInstance, onCreated } = setup();
      store.open();
      await vi.waitFor(() => expect(store.selectedVersion).not.toBeNull());
      await vi.waitFor(() => expect(store.limits).not.toBeNull());
      store.step = 3;
      store.memoryText = typed;
      await store.submit();
      expect(store.errors.memory?.code, typed).toBe('instance.invalid_memory');
      expect(store.errors.memory?.params).toEqual({ min: String(LIMITS.min_memory_mb), max: String(LIMITS.max_memory_mb) });
      expect(createInstance, typed).not.toHaveBeenCalled();
      expect(onCreated).not.toHaveBeenCalled();
      expect(store.isOpen).toBe(true);
      expect(store.isSaving).toBe(false);
    }
  });

  it('shows a name error next to the name and keeps the wizard open', async () => {
    const { store, onCreated } = setup({
      createInstance: async () => { throw new ApiError('instance.name_too_long', { max: '32' }); },
    });
    store.open();
    await vi.waitFor(() => expect(store.selectedVersion).not.toBeNull());
    store.step = 3;
    await store.submit();
    expect(store.errors.name?.code).toBe('instance.name_too_long');
    expect(store.errors.memory).toBeUndefined();
    expect(store.isOpen).toBe(true);
    expect(onCreated).not.toHaveBeenCalled();
  });

  it('sends the player back to the versions when the core rejects the version', async () => {
    const { store } = setup({
      createInstance: async () => { throw new ApiError('version.invalid_id'); },
    });
    store.open();
    await vi.waitFor(() => expect(store.selectedVersion).not.toBeNull());
    store.step = 3;
    await store.submit();
    expect(store.step).toBe(2);
    expect(store.errors.version?.code).toBe('version.invalid_id');
  });

  it('puts an unexpected failure in the general error', async () => {
    const { store } = setup({
      createInstance: async () => { throw new ApiError('storage.failed'); },
    });
    store.open();
    await vi.waitFor(() => expect(store.selectedVersion).not.toBeNull());
    await store.submit();
    expect(store.errors.general?.code).toBe('storage.failed');
  });

  it('forgets the previous attempt when it is opened again', async () => {
    const { store } = setup();
    store.open();
    await vi.waitFor(() => expect(store.selectedVersion).not.toBeNull());
    store.name = 'Otro';
    store.step = 3;
    store.close();
    store.open();
    expect(store.step).toBe(1);
    expect(store.name).toBe('Mi mundo');
  });
});
