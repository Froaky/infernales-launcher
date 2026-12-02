import { describe, expect, it, vi } from 'vitest';

import { ApiError, type HardwareDto, type HardwareReportDto } from '../../lib/api';
import { NO_HARDWARE } from './hardware-draft';
import { HardwareStore, type HardwareApi } from './hardware.store.svelte';

const DETECTED: HardwareDto = {
  cpu_name: 'Intel Core i5-12400', cpu_threads: 12, memory_mb: 16_384, gpu_names: ['NVIDIA GeForce GTX 1650'],
  disk: 'ssd', screen: { width: 1920, height: 1080 },
};

function reportWith(corrections: HardwareDto): HardwareReportDto {
  return {
    detected: DETECTED,
    corrections,
    effective: { ...DETECTED, ...Object.fromEntries(Object.entries(corrections).filter(([, value]) => value !== null && !(Array.isArray(value) && value.length === 0))) },
  };
}

function setup(overrides: Partial<HardwareApi> = {}) {
  const api: HardwareApi = {
    detectHardware: vi.fn(async () => reportWith(NO_HARDWARE)),
    correctHardware: vi.fn(async (correction: HardwareDto) => reportWith(correction)),
    ...overrides,
  };
  const onChanged = vi.fn();
  return { store: new HardwareStore(onChanged, api), api, onChanged };
}

describe('HardwareStore: reading the computer', () => {
  it('reads nothing until asked, and only once', async () => {
    const { store, api } = setup();
    expect(store.state.status).toBe('idle');
    expect(api.detectHardware).not.toHaveBeenCalled();
    await store.load();
    await store.load();
    expect(store.state.status).toBe('ready');
    expect(api.detectHardware).toHaveBeenCalledTimes(1);
  });

  it('shows the failure and reads again on retry', async () => {
    const detectHardware = vi.fn().mockRejectedValueOnce(new ApiError('storage.failed')).mockResolvedValueOnce(reportWith(NO_HARDWARE));
    const { store } = setup({ detectHardware });
    await store.load();
    expect(store.state).toMatchObject({ status: 'failed', error: { code: 'storage.failed' } });
    await store.load();
    expect(store.state.status).toBe('ready');
  });

  it('turns an unknown failure into the generic error', async () => {
    const { store } = setup({ detectHardware: vi.fn(async () => { throw new Error('boom'); }) });
    await store.load();
    expect(store.state).toMatchObject({ status: 'failed', error: { code: 'app.unknown_error' } });
  });
});

describe('HardwareStore: correcting a part', () => {
  it('opens the text box with the value in use', async () => {
    const { store } = setup();
    await store.load();
    store.startEdit('memory');
    expect(store.editing).toBe('memory');
    expect(store.text).toBe('16');
  });

  it('saves the correction, closes the box and tells what depends on the computer', async () => {
    const { store, api, onChanged } = setup();
    await store.load();
    store.startEdit('threads');
    store.setText('6');
    await store.save();
    expect(api.correctHardware).toHaveBeenCalledWith({ ...NO_HARDWARE, cpu_threads: 6 });
    expect(store.report?.corrections.cpu_threads).toBe(6);
    expect(store.editing).toBeNull();
    expect(onChanged).toHaveBeenCalledTimes(1);
  });

  it('sends the corrections it already had together with the new one', async () => {
    const { store, api } = setup();
    await store.load();
    store.startEdit('threads');
    store.setText('6');
    await store.save();
    store.startEdit('memory');
    store.setText('8');
    await store.save();
    expect(api.correctHardware).toHaveBeenLastCalledWith({ ...NO_HARDWARE, cpu_threads: 6, memory_mb: 8192 });
  });

  it('clears a correction when the text is empty', async () => {
    const { store, api } = setup();
    await store.load();
    store.startEdit('threads');
    store.setText('6');
    await store.save();
    store.startEdit('threads');
    store.setText('');
    await store.save();
    expect(api.correctHardware).toHaveBeenLastCalledWith(NO_HARDWARE);
  });

  it('goes back to the detected value in one step', async () => {
    const { store, api } = setup();
    await store.load();
    store.startEdit('memory');
    store.setText('8');
    await store.save();
    await store.useDetected('memory');
    expect(api.correctHardware).toHaveBeenLastCalledWith(NO_HARDWARE);
    expect(store.editing).toBeNull();
  });

  it('does not call the core with text that is not a number', async () => {
    const { store, api, onChanged } = setup();
    await store.load();
    store.startEdit('threads');
    store.setText('ocho');
    await store.save();
    expect(api.correctHardware).not.toHaveBeenCalled();
    expect(store.error).toMatchObject({ code: 'my_pc.error.not_a_number', params: { example: '8' } });
    expect(store.editing).toBe('threads');
    expect(onChanged).not.toHaveBeenCalled();
  });

  it('keeps the box open with the error of the core, and clears it when the player types', async () => {
    const { store, onChanged } = setup({ correctHardware: vi.fn(async () => { throw new ApiError('hardware.invalid_memory', { min: '256', max: '4194304' }); }) });
    await store.load();
    store.startEdit('memory');
    store.setText('1');
    await store.save();
    expect(store.error).toMatchObject({ code: 'hardware.invalid_memory', params: { min: '256' } });
    expect(store.editing).toBe('memory');
    expect(store.isSaving).toBe(false);
    expect(onChanged).not.toHaveBeenCalled();
    store.setText('16');
    expect(store.error).toBeNull();
  });

  it('closes the box without saving on cancel', async () => {
    const { store, api } = setup();
    await store.load();
    store.startEdit('cpu');
    store.cancelEdit();
    expect(store.editing).toBeNull();
    expect(api.correctHardware).not.toHaveBeenCalled();
  });

  it('cannot edit before the computer was read', () => {
    const { store } = setup();
    store.startEdit('cpu');
    expect(store.editing).toBeNull();
  });
});
