import { describe, expect, it } from 'vitest';

import type { HardwareDto } from '../generated/HardwareDto';
import type { UiError } from '../generated/UiError';
import { MockEvents, MockFailures } from './mock-backend';
import { MockCore } from './mock-core';

const SURVIVAL = '3f9a0c1d2e4b5a69';
const RENDIMIENTO = '5c0ffee5deadbeef';
const NOSTALGIA = '7b1e2d3c4f5a6b7c';
const NO_CORRECTIONS: HardwareDto = { cpu_name: null, cpu_threads: null, memory_mb: null, gpu_names: [], disk: null, screen: null };

const newCore = () => new MockCore(new MockEvents(), new MockFailures());

function failureOf(action: () => unknown): UiError | undefined {
  try {
    action();
  } catch (failure) {
    return failure as UiError;
  }
  return undefined;
}

describe('the simulated core: the computer', () => {
  it('reports what it detected with no corrections', () => {
    const report = newCore().run('detect_hardware', {});
    expect(report.corrections).toEqual(NO_CORRECTIONS);
    expect(report.effective).toEqual(report.detected);
  });

  it('puts the corrections on top of the detected parts and clears them when sent empty', () => {
    const core = newCore();
    const report = core.run('correct_hardware', { correction: { ...NO_CORRECTIONS, cpu_threads: 4, gpu_names: ['Intel UHD 630'] } });
    expect(report.effective).toMatchObject({ cpu_threads: 4, gpu_names: ['Intel UHD 630'], memory_mb: 16_384 });
    expect(core.run('detect_hardware', {}).corrections.cpu_threads).toBe(4);
    expect(core.run('correct_hardware', { correction: NO_CORRECTIONS }).effective).toEqual(report.detected);
  });

  it('rejects a correction with the codes and limits of the core', () => {
    const core = newCore();
    const correct = (change: Partial<HardwareDto>) => () => core.run('correct_hardware', { correction: { ...NO_CORRECTIONS, ...change } });
    expect(failureOf(correct({ cpu_threads: 0 }))).toEqual({ code: 'hardware.invalid_cores', params: { max: '1024' } });
    expect(failureOf(correct({ memory_mb: 100 }))).toEqual({ code: 'hardware.invalid_memory', params: { min: '256', max: '4194304' } });
    expect(failureOf(correct({ screen: { width: 0, height: 10 } }))?.code).toBe('hardware.invalid_screen');
    expect(failureOf(correct({ cpu_name: 'x'.repeat(101) }))?.code).toBe('hardware.invalid_name');
    expect(failureOf(correct({ gpu_names: ['a', 'b', 'c', 'd', 'e'] }))?.code).toBe('hardware.too_many_adapters');
  });
});

describe('the simulated core: the recommendation', () => {
  it('lists one row per setting in the order of the core', () => {
    const report = newCore().run('recommend_tuning', { instance_id: SURVIVAL });
    expect(report.recommendations.map((row) => row.setting)).toEqual([
      'memory', 'jvm_arguments', 'render_distance', 'max_fps', 'particles', 'graphics_mode', 'performance_mods',
    ]);
    expect(report.factors.map((factor) => factor.subject)).toEqual(['gpu', 'memory', 'cores']);
  });

  it('rates the weakest known part: a corrected integrated card makes the PC basic', () => {
    const core = newCore();
    expect(core.run('recommend_tuning', { instance_id: SURVIVAL }).tier).toBe('medium');
    core.run('correct_hardware', { correction: { ...NO_CORRECTIONS, gpu_names: ['Intel UHD Graphics 630'] } });
    const report = core.run('recommend_tuning', { instance_id: SURVIVAL });
    expect(report.tier).toBe('basic');
    expect(report.recommendations.find((row) => row.setting === 'memory')?.recommended).toEqual({ kind: 'megabytes', value: 2048 });
  });

  it('has no current value for the options of an instance that never ran, and none for the mods', () => {
    const rows = newCore().run('recommend_tuning', { instance_id: NOSTALGIA }).recommendations;
    expect(rows.find((row) => row.setting === 'render_distance')?.current).toBeNull();
    expect(rows.find((row) => row.setting === 'render_distance')?.is_change).toBe(true);
    expect(rows.find((row) => row.setting === 'performance_mods')?.current).toBeNull();
  });

  it('only applies the mods row to an instance with a loader', () => {
    const core = newCore();
    const mods = (id: string) => core.run('recommend_tuning', { instance_id: id }).recommendations.find((row) => row.setting === 'performance_mods');
    expect(mods(SURVIVAL)).toMatchObject({ is_applicable: false, is_change: false });
    expect(mods(RENDIMIENTO)).toMatchObject({ is_applicable: true, is_change: true });
  });

  it('refuses an unknown instance', () => {
    expect(failureOf(() => newCore().run('recommend_tuning', { instance_id: 'ffff' }))?.code).toBe('instance.not_found');
  });
});

describe('the simulated core: applying and undoing', () => {
  it('writes only the rows it was given and keeps a copy', () => {
    const core = newCore();
    const applied = core.run('apply_tuning', { instance_id: SURVIVAL, settings: ['render_distance', 'memory'] });
    // The memory is already what a mid-range PC gets, so only the render distance is written.
    expect(applied.settings).toEqual(['render_distance']);
    expect(applied.backup).not.toBeNull();
    expect(applied.mod_recipe).toBeNull();
    const after = core.run('recommend_tuning', { instance_id: SURVIVAL });
    const byName = (name: string) => after.recommendations.find((row) => row.setting === name);
    expect(byName('render_distance')).toMatchObject({ current: { kind: 'chunks', value: 12 }, is_change: false });
    expect(byName('memory')).toMatchObject({ current: { kind: 'megabytes', value: 4096 }, is_change: false });
    expect(byName('jvm_arguments')?.is_change).toBe(true);
    expect(byName('max_fps')?.is_change).toBe(true);
    expect(after.last_backup).toEqual(applied.backup);
  });

  it('does nothing and keeps no copy when everything ticked is already as recommended', () => {
    const core = newCore();
    core.run('apply_tuning', { instance_id: SURVIVAL, settings: ['render_distance'] });
    const again = core.run('apply_tuning', { instance_id: SURVIVAL, settings: ['render_distance'] });
    expect(again).toEqual({ settings: [], backup: null, mod_recipe: null });
  });

  it('offers the recipe of mods and installs nothing', () => {
    const core = newCore();
    const applied = core.run('apply_tuning', { instance_id: RENDIMIENTO, settings: ['performance_mods'] });
    expect(applied).toEqual({ settings: [], backup: null, mod_recipe: 'smooth-performance' });
  });

  it('goes back one change at a time, exactly, and then has nothing to undo', () => {
    const core = newCore();
    core.run('apply_tuning', { instance_id: SURVIVAL, settings: ['render_distance'] });
    core.run('apply_tuning', { instance_id: SURVIVAL, settings: ['max_fps', 'memory'] });
    core.run('undo_tuning', { instance_id: SURVIVAL });
    const middle = core.run('recommend_tuning', { instance_id: SURVIVAL });
    expect(middle.recommendations.find((row) => row.setting === 'render_distance')?.is_change).toBe(false);
    expect(middle.recommendations.find((row) => row.setting === 'max_fps')?.current).toEqual({ kind: 'frames_per_second', value: 260 });
    core.run('undo_tuning', { instance_id: SURVIVAL });
    const rows = core.run('recommend_tuning', { instance_id: SURVIVAL });
    expect(rows.last_backup).toBeNull();
    expect(rows.recommendations.find((row) => row.setting === 'render_distance')?.current).toEqual({ kind: 'chunks', value: 16 });
    expect(failureOf(() => core.run('undo_tuning', { instance_id: SURVIVAL }))?.code).toBe('tuning.nothing_to_undo');
  });

  it('writes the options of an instance that never ran, and undoing leaves it without them', () => {
    const core = newCore();
    core.run('apply_tuning', { instance_id: NOSTALGIA, settings: ['render_distance'] });
    expect(core.run('recommend_tuning', { instance_id: NOSTALGIA }).recommendations.find((row) => row.setting === 'render_distance')?.current).toEqual({ kind: 'chunks', value: 12 });
    core.run('undo_tuning', { instance_id: NOSTALGIA });
    expect(core.run('recommend_tuning', { instance_id: NOSTALGIA }).recommendations.find((row) => row.setting === 'render_distance')?.current).toBeNull();
  });

  it('refuses to change an instance that is playing', () => {
    const core = newCore();
    core.run('set_account', { name: 'Steve' });
    core.run('play_instance', { instance_id: SURVIVAL });
    expect(failureOf(() => core.run('apply_tuning', { instance_id: SURVIVAL, settings: ['memory'] }))).toEqual({ code: 'operation.already_running', params: { instance_id: SURVIVAL } });
    expect(failureOf(() => core.run('undo_tuning', { instance_id: SURVIVAL }))?.code).toBe('operation.already_running');
  });
});
