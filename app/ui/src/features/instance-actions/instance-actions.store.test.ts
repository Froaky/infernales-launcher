import { describe, expect, it, vi } from 'vitest';

import { ApiError, type InstanceDto } from '../../lib/api';
import { InstanceActionsStore, type InstanceActionsApi } from './instance-actions.store.svelte';

const INSTANCE: InstanceDto = {
  id: 'abc', name: 'Survival', version: '1.20.1', loader: 'vanilla', loader_version: null, memory_mb: 2048,
  jvm_arguments: [], display: { mode: 'game_default' }, created_at: 0, last_played: null,
};

function setup(options: { isBusy?: boolean; api?: Partial<InstanceActionsApi> } = {}) {
  const renameInstance = vi.fn(async (_id: string, name: string) => ({ ...INSTANCE, name }));
  const duplicateInstance = vi.fn(async (_id: string, name: string) => ({ ...INSTANCE, id: 'copy', name }));
  const openInstanceFolder = vi.fn(async () => {});
  const onChanged = vi.fn();
  const onRepair = vi.fn();
  const store = new InstanceActionsStore(
    () => options.isBusy ?? false,
    (name) => `${name} (copy)`,
    onChanged,
    onRepair,
    { renameInstance, duplicateInstance, openInstanceFolder, ...options.api },
  );
  return { store, renameInstance, duplicateInstance, openInstanceFolder, onChanged, onRepair };
}

describe('InstanceActionsStore: rename', () => {
  it('opens with the current name and renames with what is typed', async () => {
    const { store, renameInstance, onChanged } = setup();
    store.openRename(INSTANCE);
    expect(store.name).toBe('Survival');
    store.name = 'Nuevo';
    await store.confirm();
    expect(renameInstance).toHaveBeenCalledWith('abc', 'Nuevo');
    expect(store.dialog).toBeNull();
    expect(onChanged).toHaveBeenCalledWith(expect.objectContaining({ name: 'Nuevo' }));
  });

  it('keeps the dialog open and shows the core error when the name is refused', async () => {
    const { store, onChanged } = setup({
      api: {
        renameInstance: async () => {
          throw new ApiError('instance.name_empty');
        },
      },
    });
    store.openRename(INSTANCE);
    store.name = '';
    await store.confirm();
    expect(store.error?.code).toBe('instance.name_empty');
    expect(store.dialog).not.toBeNull();
    expect(onChanged).not.toHaveBeenCalled();
  });

  it('does not open for a busy instance', () => {
    const { store } = setup({ isBusy: true });
    store.openRename(INSTANCE);
    expect(store.dialog).toBeNull();
  });
});

describe('InstanceActionsStore: duplicate', () => {
  it('proposes a name for the copy and duplicates with the chosen one', async () => {
    const { store, duplicateInstance, onChanged } = setup();
    store.openDuplicate(INSTANCE);
    expect(store.name).toBe('Survival (copy)');
    await store.confirm();
    expect(duplicateInstance).toHaveBeenCalledWith('abc', 'Survival (copy)');
    expect(onChanged).toHaveBeenCalledWith(expect.objectContaining({ id: 'copy' }));
    expect(store.dialog).toBeNull();
  });

  it('is working, and cannot be closed or repeated, while the copy runs', async () => {
    let finish: () => void = () => {};
    const slow = vi.fn(() => new Promise<InstanceDto>((resolve) => (finish = () => resolve({ ...INSTANCE, id: 'copy' }))));
    const { store } = setup({ api: { duplicateInstance: slow } });
    store.openDuplicate(INSTANCE);
    const running = store.confirm();
    expect(store.isWorking).toBe(true);
    store.cancel();
    void store.confirm();
    expect(store.dialog).not.toBeNull();
    finish();
    await running;
    expect(slow).toHaveBeenCalledTimes(1);
    expect(store.isWorking).toBe(false);
  });

  it('reports a source that became busy while the dialog was open', async () => {
    const { store } = setup({
      api: {
        duplicateInstance: async () => {
          throw new ApiError('game.already_running', { instance_id: 'abc' });
        },
      },
    });
    store.openDuplicate(INSTANCE);
    await store.confirm();
    expect(store.error?.code).toBe('game.already_running');
    expect(store.isWorking).toBe(false);
  });
});

describe('InstanceActionsStore: repair and folders', () => {
  it('asks to confirm and then starts the repair', async () => {
    const { store, onRepair } = setup();
    store.openRepair(INSTANCE);
    expect(store.dialog).toMatchObject({ kind: 'repair', instanceId: 'abc' });
    expect(onRepair).not.toHaveBeenCalled();
    await store.confirm();
    expect(onRepair).toHaveBeenCalledWith('abc');
    expect(store.dialog).toBeNull();
  });

  it('repairs nothing when the player cancels', async () => {
    const { store, onRepair } = setup();
    store.openRepair(INSTANCE);
    store.cancel();
    await store.confirm();
    expect(onRepair).not.toHaveBeenCalled();
  });

  it('opens the game and logs folders', async () => {
    const { store, openInstanceFolder } = setup();
    await store.openFolder('abc', 'game');
    await store.openFolder('abc', 'logs');
    expect(openInstanceFolder.mock.calls).toEqual([['abc', 'game'], ['abc', 'logs']]);
    expect(store.folderError).toBeNull();
  });

  it('keeps the error when the file manager cannot be opened, and clears it on the next try', async () => {
    const failing = vi.fn().mockRejectedValueOnce(new ApiError('folder.unavailable')).mockResolvedValueOnce(undefined);
    const { store } = setup({ api: { openInstanceFolder: failing } });
    await store.openFolder('abc', 'logs');
    expect(store.folderError?.code).toBe('folder.unavailable');
    await store.openFolder('abc', 'logs');
    expect(store.folderError).toBeNull();
  });
});
