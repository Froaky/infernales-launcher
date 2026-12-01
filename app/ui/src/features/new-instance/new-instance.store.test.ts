import { describe, expect, it, vi } from 'vitest';

import { ApiError, type AccountDto, type InstanceDto, type VersionDto, type VersionKindDto } from '../../lib/api';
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
  const listLoaders = vi.fn(async () => [{ loader: 'fabric' as const, recommended_version: '0.20.1' }]);
  const setAccount = vi.fn(async (name: string): Promise<AccountDto> => ({ name, uuid: 'u' }));
  const account = { hasAccount: vi.fn(() => true), remember: vi.fn() };
  const api: NewInstanceApi = {
    listVersions, getInstanceLimits: async () => LIMITS, createInstance, listLoaders, setAccount, ...overrides,
  };
  const store = new NewInstanceStore(() => 'Mi mundo', account, onCreated, api);
  return { store, listVersions, createInstance, onCreated, listLoaders, setAccount, account };
}

describe('NewInstanceStore', () => {
  it('opens on one screen with plain Minecraft, the stable versions and the first one chosen', async () => {
    const { store } = setup();
    store.open();
    await vi.waitFor(() => expect(store.versions.status).toBe('ready'));
    expect(store.kind).toBe('vanilla');
    expect(store.isAdvancedOpen).toBe(false);
    expect(store.intent).toBe('play');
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

  it('creates the instance in one go with the recommended memory when none is typed', async () => {
    const { store, createInstance, onCreated } = setup();
    store.open();
    await vi.waitFor(() => expect(store.selectedVersion).not.toBeNull());
    await vi.waitFor(() => expect(store.memoryText).not.toBe(''));
    store.memoryText = '';
    await store.submit();
    expect(createInstance).toHaveBeenCalledWith({ name: 'Mi mundo', version: '1.21.4', loader: 'vanilla', memory_mb: null });
    expect(onCreated).toHaveBeenCalledWith(CREATED, 'play');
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
      store.memoryText = typed;
      await store.submit();
      expect(store.errors.memory?.code, typed).toBe('instance.invalid_memory');
      expect(store.errors.memory?.params).toEqual({ min: String(LIMITS.min_memory_mb), max: String(LIMITS.max_memory_mb) });
      expect(createInstance, typed).not.toHaveBeenCalled();
      expect(onCreated).not.toHaveBeenCalled();
      expect(store.isOpen).toBe(true);
      expect(store.isSaving).toBe(false);
      expect(store.isAdvancedOpen, 'the error must not stay hidden inside Advanced').toBe(true);
    }
  });

  it('shows a name error next to the name and keeps the wizard open', async () => {
    const { store, onCreated } = setup({
      createInstance: async () => { throw new ApiError('instance.name_too_long', { max: '32' }); },
    });
    store.open();
    await vi.waitFor(() => expect(store.selectedVersion).not.toBeNull());
    await store.submit();
    expect(store.errors.name?.code).toBe('instance.name_too_long');
    expect(store.errors.memory).toBeUndefined();
    expect(store.isOpen).toBe(true);
    expect(onCreated).not.toHaveBeenCalled();
  });

  it('opens the list of versions when the core rejects the version', async () => {
    const { store } = setup({
      createInstance: async () => { throw new ApiError('version.invalid_id'); },
    });
    store.open();
    await vi.waitFor(() => expect(store.selectedVersion).not.toBeNull());
    await store.submit();
    expect(store.isVersionPickerOpen).toBe(true);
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
    store.setKind('mods');
    store.isAdvancedOpen = true;
    store.close();
    store.open();
    expect(store.kind).toBe('vanilla');
    expect(store.isAdvancedOpen).toBe(false);
    expect(store.name).toBe('Mi mundo');
  });

  describe('the player name', () => {
    it('is asked on the same screen only while there is no account', () => {
      const { store, account } = setup();
      account.hasAccount.mockReturnValue(false);
      expect(store.needsPlayerName).toBe(true);
      account.hasAccount.mockReturnValue(true);
      expect(store.needsPlayerName).toBe(false);
    });

    it('is saved before the instance is created and handed to the account', async () => {
      const { store, setAccount, account, createInstance, onCreated } = setup();
      account.hasAccount.mockReturnValue(false);
      store.open();
      await vi.waitFor(() => expect(store.selectedVersion).not.toBeNull());
      store.playerName = ' Steve_99 ';
      await store.submit();
      expect(setAccount).toHaveBeenCalledWith('Steve_99');
      expect(account.remember).toHaveBeenCalledWith({ name: 'Steve_99', uuid: 'u' });
      expect(createInstance).toHaveBeenCalledTimes(1);
      expect(onCreated).toHaveBeenCalledWith(CREATED, 'play');
    });

    it('shows its error next to the field and creates nothing', async () => {
      const { store, createInstance, account, onCreated } = setup({
        setAccount: async () => { throw new ApiError('account.name_length', { min: '3', max: '16' }); },
      });
      account.hasAccount.mockReturnValue(false);
      store.open();
      await vi.waitFor(() => expect(store.selectedVersion).not.toBeNull());
      await store.submit();
      expect(store.errors.player?.code).toBe('account.name_length');
      expect(createInstance).not.toHaveBeenCalled();
      expect(onCreated).not.toHaveBeenCalled();
      expect(store.isOpen).toBe(true);
    });

    it('is not saved again when there is an account', async () => {
      const { store, setAccount } = setup();
      store.open();
      await vi.waitFor(() => expect(store.selectedVersion).not.toBeNull());
      await store.submit();
      expect(setAccount).not.toHaveBeenCalled();
    });
  });

  describe('with mods', () => {
    it('asks the loader service only once the player wants mods, once per version', async () => {
      const { store, listLoaders } = setup();
      store.open();
      await vi.waitFor(() => expect(store.selectedVersion).not.toBeNull());
      expect(listLoaders).not.toHaveBeenCalled();
      store.setKind('mods');
      await vi.waitFor(() => expect(store.loaders?.status).toBe('ready'));
      store.selectVersion('1.20.1');
      await vi.waitFor(() => expect(listLoaders).toHaveBeenCalledWith('1.20.1'));
      store.selectVersion('1.21.4');
      expect(listLoaders).toHaveBeenCalledTimes(2);
    });

    it('lets the core pick the loader by default and hands over to the mods screen', async () => {
      const { store, createInstance, onCreated } = setup();
      store.open();
      store.setKind('mods');
      await vi.waitFor(() => expect(store.loaders?.status).toBe('ready'));
      expect(store.intent).toBe('mods');
      await store.submit();
      expect(createInstance).toHaveBeenCalledWith(expect.objectContaining({ loader: 'auto' }));
      expect(onCreated).toHaveBeenCalledWith(CREATED, 'mods');
    });

    it('sends fabric when the player names it in Advanced', async () => {
      const { store, createInstance } = setup();
      store.open();
      store.setKind('mods');
      await vi.waitFor(() => expect(store.loaders?.status).toBe('ready'));
      store.loaderPick = 'fabric';
      await store.submit();
      expect(createInstance).toHaveBeenCalledWith(expect.objectContaining({ loader: 'fabric' }));
    });

    it('does not create when no loader supports the version and suggests the newest stable one', async () => {
      const { store, createInstance } = setup({ listLoaders: async () => [] });
      store.open();
      await vi.waitFor(() => expect(store.selectedVersion).toBe('1.21.4'));
      store.selectVersion('1.20.1');
      store.setKind('mods');
      await vi.waitFor(() => expect(store.hasNoLoader).toBe(true));
      expect(store.canSubmit).toBe(false);
      expect(store.suggestedVersion).toBe('1.21.4');
      await store.submit();
      expect(createInstance).not.toHaveBeenCalled();
    });

    it('does not offer a suggestion when the newest stable version is already chosen', async () => {
      const { store } = setup({ listLoaders: async () => [] });
      store.open();
      await vi.waitFor(() => expect(store.selectedVersion).toBe('1.21.4'));
      expect(store.suggestedVersion).toBeNull();
    });

    it('can try again when the loader service fails', async () => {
      let fails = true;
      const { store } = setup({
        listLoaders: async () => {
          if (fails) throw new ApiError('loader.unreachable');
          return [{ loader: 'fabric', recommended_version: '0.20.1' }];
        },
      });
      store.open();
      store.setKind('mods');
      await vi.waitFor(() => expect(store.loaders?.status).toBe('failed'));
      fails = false;
      await store.loadLoaders('1.21.4', true);
      expect(store.loaders?.status).toBe('ready');
    });

    it('shows a loader error of the core next to the mods option', async () => {
      const { store } = setup({ createInstance: async () => { throw new ApiError('loader.unreachable'); } });
      store.open();
      store.setKind('mods');
      await vi.waitFor(() => expect(store.loaders?.status).toBe('ready'));
      await store.submit();
      expect(store.errors.loader?.code).toBe('loader.unreachable');
    });
  });
});
