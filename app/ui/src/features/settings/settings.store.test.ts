import { describe, expect, it, vi } from 'vitest';

import { ApiError, type SettingsDto } from '../../lib/api';
import { SettingsStore, type SettingsApi } from './settings.store.svelte';

const SAVED: SettingsDto = { language: 'en', on_game_start: 'keep_open' };

function setup(overrides: Partial<SettingsApi> = {}) {
  const applyLanguage = vi.fn();
  const updateSettings = vi.fn(async (settings: SettingsDto) => settings);
  const api: SettingsApi = { getSettings: async () => SAVED, updateSettings, ...overrides };
  return { store: new SettingsStore(applyLanguage, api), applyLanguage, updateSettings };
}

describe('SettingsStore', () => {
  it('applies the saved language when it loads', async () => {
    const { store, applyLanguage } = setup();
    await store.load();
    expect(store.saved).toEqual(SAVED);
    expect(applyLanguage).toHaveBeenCalledWith('en');
  });

  it('still applies a language when reading fails', async () => {
    const { store, applyLanguage } = setup({
      getSettings: async () => {
        throw new ApiError('settings.corrupt');
      },
    });
    await store.load();
    expect(store.error?.code).toBe('settings.corrupt');
    expect(applyLanguage).toHaveBeenCalledWith('es');
  });

  it('applies a new language before it is saved', async () => {
    const order: string[] = [];
    const { store, applyLanguage } = setup({
      updateSettings: async (settings) => {
        order.push('saved');
        return settings;
      },
    });
    await store.load();
    applyLanguage.mockImplementation(() => order.push('applied'));
    await store.setLanguage('es');
    expect(order).toEqual(['applied', 'saved']);
    expect(store.saved).toEqual({ language: 'es', on_game_start: 'keep_open' });
  });

  it('sends the language and the game-start choice together', async () => {
    const { store, updateSettings } = setup();
    await store.load();
    await store.setOnGameStart('minimize');
    expect(updateSettings).toHaveBeenCalledWith({ language: 'en', on_game_start: 'minimize' });
  });

  it('goes back to the saved language and reports the error when saving fails', async () => {
    const { store, applyLanguage } = setup({
      updateSettings: async () => {
        throw new ApiError('storage.failed');
      },
    });
    await store.load();
    applyLanguage.mockClear();
    await store.setLanguage('es');
    expect(applyLanguage.mock.calls.map(([language]) => language)).toEqual(['es', 'en']);
    expect(store.saved.language).toBe('en');
    expect(store.error?.code).toBe('storage.failed');
    expect(store.isSaving).toBe(false);
  });

  it('does nothing when the choice has not changed', async () => {
    const { store, applyLanguage, updateSettings } = setup();
    await store.load();
    applyLanguage.mockClear();
    await store.setLanguage('en');
    await store.setOnGameStart('keep_open');
    expect(applyLanguage).not.toHaveBeenCalled();
    expect(updateSettings).not.toHaveBeenCalled();
  });
});
