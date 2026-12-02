import { describe, expect, it, vi } from 'vitest';

import { ApiError, type InstanceDto, type RecommendationDto, type SettingDto, type TuningReportDto } from '../../lib/api';
import { TuningStore, type TuningApi } from './tuning.store.svelte';

const VANILLA = '3f9a0c1d2e4b5a69';
const FABRIC = '5c0ffee5deadbeef';

function instance(id: string, loader: InstanceDto['loader']): InstanceDto {
  return {
    id, name: id, version: '1.20.1', loader, loader_version: loader === 'vanilla' ? null : '0.20.1', memory_mb: 4096,
    jvm_arguments: [], display: { mode: 'game_default' }, created_at: 0, last_played: null,
  };
}

const INSTANCES = [instance(VANILLA, 'vanilla'), instance(FABRIC, 'fabric')];

function row(setting: SettingDto, isChange = true): RecommendationDto {
  return {
    setting, current: null, recommended: { kind: 'chunks', value: 12 }, reason: { key: 'tuning.reason.render_distance.medium', params: {} },
    is_applicable: true, is_change: isChange,
  };
}

function report(overrides: Partial<TuningReportDto> = {}): TuningReportDto {
  return {
    hardware: { cpu_name: null, cpu_threads: null, memory_mb: null, gpu_names: [], disk: null, screen: null },
    tier: 'medium', factors: [], last_backup: null,
    recommendations: [row('memory'), row('render_distance'), row('max_fps', false), row('performance_mods')],
    ...overrides,
  };
}

function setup(overrides: Partial<TuningApi> = {}) {
  const api: TuningApi = {
    recommendTuning: vi.fn(async () => report()),
    applyTuning: vi.fn(async (_id: string, settings: readonly SettingDto[]) => ({ settings: [...settings], backup: { taken_at: 100 }, mod_recipe: null })),
    undoTuning: vi.fn(async () => ({ taken_at: 100 })),
    ...overrides,
  };
  const onChanged = vi.fn();
  const onModRecipe = vi.fn();
  const store = new TuningStore(() => INSTANCES, onChanged, onModRecipe, api);
  return { store, api, onChanged, onModRecipe };
}

/** Lets the pending answers of the fake core arrive. */
const settle = () => new Promise<void>((resolve) => setTimeout(resolve, 0));

describe('TuningStore: choosing the instance', () => {
  it('asks nothing until the screen opens', () => {
    const { api } = setup();
    expect(api.recommendTuning).not.toHaveBeenCalled();
  });

  it('starts on the preferred instance, else the first one with a loader', async () => {
    const preferred = setup();
    preferred.store.ensureInstance(VANILLA);
    expect(preferred.store.instanceId).toBe(VANILLA);
    const fallback = setup();
    fallback.store.ensureInstance('missing');
    expect(fallback.store.instanceId).toBe(FABRIC);
    await settle();
    expect(fallback.api.recommendTuning).toHaveBeenCalledWith(FABRIC);
  });

  it('keeps its instance and does not ask again when the screen is shown again', async () => {
    const { store, api } = setup();
    store.ensureInstance(FABRIC);
    await settle();
    store.ensureInstance(VANILLA);
    expect(store.instanceId).toBe(FABRIC);
    expect(api.recommendTuning).toHaveBeenCalledTimes(1);
  });

  it('ticks the rows that change something, not the mods', async () => {
    const { store } = setup();
    store.ensureInstance(FABRIC);
    await settle();
    expect([...store.ticks]).toEqual(['memory', 'render_distance']);
    expect(store.tickedCount).toBe(2);
  });

  it('ignores the answer of an instance the player already left', async () => {
    let answerFirst: (value: TuningReportDto) => void = () => {};
    const recommendTuning = vi.fn()
      .mockImplementationOnce(() => new Promise<TuningReportDto>((resolve) => { answerFirst = resolve; }))
      .mockResolvedValueOnce(report({ tier: 'high' }));
    const { store } = setup({ recommendTuning });
    store.ensureInstance(VANILLA);
    store.select(FABRIC);
    await settle();
    answerFirst(report({ tier: 'basic' }));
    await settle();
    expect(store.report?.tier).toBe('high');
  });

  it('shows the failure and calculates again on retry', async () => {
    const recommendTuning = vi.fn().mockRejectedValueOnce(new ApiError('tuning.options_unreadable')).mockResolvedValueOnce(report());
    const { store } = setup({ recommendTuning });
    store.ensureInstance(FABRIC);
    await settle();
    expect(store.state).toMatchObject({ status: 'failed', error: { code: 'tuning.options_unreadable' } });
    await store.retry();
    expect(store.state.status).toBe('ready');
  });

  it('calculates again, keeping the table, when asked to reload', async () => {
    const { store, api } = setup();
    store.ensureInstance(FABRIC);
    await settle();
    const pending = store.reload();
    expect(store.state.status).toBe('ready');
    await pending;
    expect(api.recommendTuning).toHaveBeenCalledTimes(2);
  });
});

describe('TuningStore: ticking', () => {
  it('toggles a row and ignores one that would change nothing', async () => {
    const { store } = setup();
    store.ensureInstance(FABRIC);
    await settle();
    store.toggle('memory');
    store.toggle('max_fps');
    store.toggle('performance_mods');
    expect([...store.ticks].sort()).toEqual(['performance_mods', 'render_distance']);
  });
});

describe('TuningStore: applying', () => {
  it('sends only the ticked rows, to the chosen instance', async () => {
    const { store, api, onChanged } = setup();
    store.ensureInstance(FABRIC);
    await settle();
    store.toggle('memory');
    await store.apply();
    expect(api.applyTuning).toHaveBeenCalledWith(FABRIC, ['render_distance']);
    expect(onChanged).toHaveBeenCalledWith(FABRIC);
    expect(store.lastOutcome).toMatchObject({ kind: 'applied', result: { settings: ['render_distance'] } });
    expect(api.recommendTuning).toHaveBeenCalledTimes(2);
  });

  it('does nothing when no row is ticked', async () => {
    const { store, api } = setup();
    store.ensureInstance(FABRIC);
    await settle();
    store.toggle('memory');
    store.toggle('render_distance');
    await store.apply();
    expect(api.applyTuning).not.toHaveBeenCalled();
  });

  it('does not refresh the library when nothing was written', async () => {
    const { store, onChanged } = setup({ applyTuning: vi.fn(async () => ({ settings: [], backup: null, mod_recipe: null })) });
    store.ensureInstance(FABRIC);
    await settle();
    await store.apply();
    expect(onChanged).not.toHaveBeenCalled();
    expect(store.lastOutcome).toMatchObject({ kind: 'applied', result: { settings: [] } });
  });

  it('shows the error of a busy instance and retries the same rows', async () => {
    const applyTuning = vi.fn()
      .mockRejectedValueOnce(new ApiError('game.already_running', { instance_id: FABRIC }))
      .mockResolvedValueOnce({ settings: ['memory', 'render_distance'], backup: { taken_at: 5 }, mod_recipe: null });
    const { store } = setup({ applyTuning });
    store.ensureInstance(FABRIC);
    await settle();
    await store.apply();
    expect(store.actionError).toMatchObject({ code: 'game.already_running' });
    expect(store.isApplying).toBe(false);
    await store.retryAction();
    expect(store.actionError).toBeNull();
    expect(applyTuning).toHaveBeenCalledTimes(2);
    expect(store.lastOutcome?.kind).toBe('applied');
  });

  it('only offers the mods: it never installs anything', async () => {
    const applyTuning = vi.fn(async () => ({ settings: ['memory' as const], backup: { taken_at: 5 }, mod_recipe: 'smooth-performance' }));
    const { store, onModRecipe } = setup({ applyTuning });
    store.ensureInstance(FABRIC);
    await settle();
    store.toggle('performance_mods');
    await store.apply();
    expect(onModRecipe).not.toHaveBeenCalled();
    store.continueWithMods();
    expect(onModRecipe).toHaveBeenCalledExactlyOnceWith(FABRIC, 'smooth-performance');
  });

  it('has nothing to continue with when the mods row was not ticked', async () => {
    const { store, onModRecipe } = setup();
    store.ensureInstance(FABRIC);
    await settle();
    await store.apply();
    store.continueWithMods();
    expect(onModRecipe).not.toHaveBeenCalled();
  });

  it('shows what was applied only for the instance it was applied to', async () => {
    const { store } = setup();
    store.ensureInstance(FABRIC);
    await settle();
    await store.apply();
    store.select(VANILLA);
    expect(store.lastOutcome).toBeNull();
  });
});

describe('TuningStore: going back', () => {
  const withCopy = () => report({ last_backup: { taken_at: 100 } });

  it('cannot ask to undo without a copy', async () => {
    const { store } = setup();
    store.ensureInstance(FABRIC);
    await settle();
    expect(store.canUndo).toBe(false);
    store.askUndo();
    expect(store.undoPhase).toBe('idle');
  });

  it('restores nothing until the player confirms', async () => {
    const { store, api } = setup({ recommendTuning: vi.fn(async () => withCopy()) });
    store.ensureInstance(FABRIC);
    await settle();
    expect(store.canUndo).toBe(true);
    store.askUndo();
    expect(store.undoPhase).toBe('confirming');
    expect(api.undoTuning).not.toHaveBeenCalled();
    store.cancelUndo();
    expect(store.undoPhase).toBe('idle');
    expect(api.undoTuning).not.toHaveBeenCalled();
  });

  it('restores the copy once confirmed and reads the recommendation again', async () => {
    const { store, api, onChanged } = setup({ recommendTuning: vi.fn(async () => withCopy()) });
    store.ensureInstance(FABRIC);
    await settle();
    store.askUndo();
    await store.confirmUndo();
    expect(api.undoTuning).toHaveBeenCalledWith(FABRIC);
    expect(onChanged).toHaveBeenCalledWith(FABRIC);
    expect(store.lastOutcome).toMatchObject({ kind: 'undone', backup: { taken_at: 100 } });
    expect(store.undoPhase).toBe('idle');
    expect(api.recommendTuning).toHaveBeenCalledTimes(2);
  });

  it('shows the failure and asks for the confirmation again on retry', async () => {
    const undoTuning = vi.fn().mockRejectedValueOnce(new ApiError('operation.already_running', { instance_id: FABRIC })).mockResolvedValueOnce({ taken_at: 100 });
    const { store } = setup({ recommendTuning: vi.fn(async () => withCopy()), undoTuning });
    store.ensureInstance(FABRIC);
    await settle();
    store.askUndo();
    await store.confirmUndo();
    expect(store.actionError).toMatchObject({ code: 'operation.already_running' });
    expect(store.undoPhase).toBe('idle');
    await store.retryAction();
    expect(store.undoPhase).toBe('confirming');
    expect(store.actionError).toBeNull();
  });

  it('cannot apply while the confirmation is open', async () => {
    const { store, api } = setup({ recommendTuning: vi.fn(async () => withCopy()) });
    store.ensureInstance(FABRIC);
    await settle();
    store.askUndo();
    await store.apply();
    expect(api.applyTuning).not.toHaveBeenCalled();
  });
});
