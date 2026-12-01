import { describe, expect, it, vi } from 'vitest';

import { ApiError, type InstanceDto, type InstanceLimitsDto, type InstanceSettingsDto } from '../../lib/api';
import { InstanceSettingsStore, type InstanceSettingsApi } from './instance-settings.store.svelte';

const LIMITS: InstanceLimitsDto = {
  default_memory_mb: 4096, min_memory_mb: 512, max_memory_mb: 12288, total_memory_mb: 16384,
  recommended_memory_mb: 4096, max_name_length: 32, max_jvm_arguments: 32, max_jvm_argument_length: 256,
  min_window_side: 320, max_window_side: 16384,
};

const INSTANCE: InstanceDto = {
  id: 'abc', name: 'Survival', version: '1.20.1', loader: 'vanilla', loader_version: null, memory_mb: 2048,
  jvm_arguments: [], display: { mode: 'game_default' }, created_at: 0, last_played: null,
};

function setup(overrides: Partial<InstanceSettingsApi> = {}) {
  const updateInstanceSettings = vi.fn(async (id: string, settings: InstanceSettingsDto) => ({
    ...INSTANCE, id, ...settings,
  }));
  const onSaved = vi.fn();
  const api: InstanceSettingsApi = { getInstanceLimits: async () => LIMITS, updateInstanceSettings, ...overrides };
  const store = new InstanceSettingsStore(onSaved, api);
  store.bind(INSTANCE);
  return { store, updateInstanceSettings, onSaved };
}

describe('InstanceSettingsStore', () => {
  it('starts with what the instance has saved and loads the limits', async () => {
    const { store } = setup();
    expect(store.draft).toMatchObject({ memoryMb: 2048, display: 'game_default' });
    expect(store.isChanged).toBe(false);
    await vi.waitFor(() => expect(store.limits).toEqual(LIMITS));
  });

  it('sends memory, arguments and window together', async () => {
    const { store, updateInstanceSettings, onSaved } = setup();
    store.edit({ memoryMb: 4096, argumentsText: '-XX:+UseG1GC\n', display: 'window', widthText: '1000', heightText: '600' });
    expect(store.isChanged).toBe(true);
    await store.save();
    expect(updateInstanceSettings).toHaveBeenCalledWith('abc', {
      memory_mb: 4096, jvm_arguments: ['-XX:+UseG1GC'], display: { mode: 'window', width: 1000, height: 600 },
    });
    expect(store.status).toBe('saved');
    expect(store.isChanged).toBe(false);
    expect(onSaved).toHaveBeenCalledOnce();
  });

  it('does not call the core when nothing changed', async () => {
    const { store, updateInstanceSettings } = setup();
    await store.save();
    expect(updateInstanceSettings).not.toHaveBeenCalled();
  });

  it('shows the error of the core next to the memory field', async () => {
    const { store } = setup({
      updateInstanceSettings: async () => {
        throw new ApiError('instance.memory_above_computer', { max: '12288' });
      },
    });
    store.edit({ memoryMb: 99999 });
    await store.save();
    expect(store.errors.memory?.code).toBe('instance.memory_above_computer');
    expect(store.errors.memory?.params).toEqual({ max: '12288' });
    expect(store.status).toBe('idle');
    expect(store.draft?.memoryMb).toBe(99999);
  });

  it('puts JVM errors on the arguments and a busy instance in the general slot', async () => {
    let code = 'instance.jvm_argument_memory';
    const { store } = setup({
      updateInstanceSettings: async () => {
        throw new ApiError(code, { argument: '-Xmx4G' });
      },
    });
    store.edit({ argumentsText: '-Xmx4G' });
    await store.save();
    expect(store.errors.arguments?.code).toBe('instance.jvm_argument_memory');
    code = 'game.already_running';
    await store.save();
    expect(store.errors.general?.code).toBe('game.already_running');
    expect(store.errors.arguments).toBeUndefined();
  });

  it('never sends a window side that is not a number', async () => {
    const { store, updateInstanceSettings } = setup();
    store.edit({ display: 'window', widthText: 'wide' });
    await store.save();
    expect(updateInstanceSettings).not.toHaveBeenCalled();
    expect(store.errors.display?.code).toBe('instance.invalid_resolution');
  });

  it('forgets the errors and the saved notice as soon as the player edits again', async () => {
    const { store } = setup();
    store.edit({ memoryMb: 4096 });
    await store.save();
    expect(store.status).toBe('saved');
    store.edit({ memoryMb: 3072 });
    expect(store.status).toBe('idle');
  });

  it('keeps the draft for the same instance and drops it for another one', () => {
    const { store } = setup();
    store.edit({ memoryMb: 4096 });
    store.bind({ ...INSTANCE, name: 'Renamed' });
    expect(store.draft?.memoryMb).toBe(4096);
    store.bind({ ...INSTANCE, id: 'other', memory_mb: 1024 });
    expect(store.draft?.memoryMb).toBe(1024);
  });

  it('goes back to the saved values on reset', () => {
    const { store } = setup();
    store.edit({ memoryMb: 4096, argumentsText: '-A' });
    store.reset();
    expect(store.draft?.memoryMb).toBe(2048);
    expect(store.isChanged).toBe(false);
  });

  it('ignores a second save while one is running', async () => {
    let finish: () => void = () => {};
    const slowUpdate = vi.fn(
      () => new Promise<InstanceDto>((resolve) => (finish = () => resolve({ ...INSTANCE, memory_mb: 4096 }))),
    );
    const { store } = setup({ updateInstanceSettings: slowUpdate });
    store.edit({ memoryMb: 4096 });
    const first = store.save();
    void store.save();
    expect(store.status).toBe('saving');
    finish();
    await first;
    expect(slowUpdate).toHaveBeenCalledTimes(1);
  });
});
