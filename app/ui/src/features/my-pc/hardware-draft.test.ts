import { describe, expect, it } from 'vitest';

import type { HardwareDto } from '../../lib/api';
import { draftText, isKnown, NO_HARDWARE, sourceOf, withCorrection } from './hardware-draft';

const DETECTED: HardwareDto = {
  cpu_name: 'Intel Core i5-12400', cpu_threads: 12, memory_mb: 16_384, gpu_names: ['NVIDIA GeForce GTX 1650'],
  disk: 'ssd', screen: { width: 1920, height: 1080 },
};

function corrected(correction: ReturnType<typeof withCorrection>): HardwareDto {
  if (!correction.ok) throw new Error(`expected a correction, got ${correction.code}`);
  return correction.correction;
}

describe('where a part comes from', () => {
  it('says corrected, detected or missing', () => {
    const report = { detected: { ...DETECTED, disk: null }, corrections: { ...NO_HARDWARE, cpu_threads: 6 } };
    expect(sourceOf(report, 'threads')).toBe('corrected');
    expect(sourceOf(report, 'cpu')).toBe('detected');
    expect(sourceOf(report, 'disk')).toBe('missing');
  });

  it('knows an empty list of adapters is unknown', () => {
    expect(isKnown(NO_HARDWARE, 'gpu')).toBe(false);
    expect(isKnown(DETECTED, 'gpu')).toBe(true);
  });
});

describe('the text a part starts with', () => {
  it('shows memory in gigabytes and the screen as width x height', () => {
    expect(draftText(DETECTED, 'memory')).toBe('16');
    expect(draftText({ ...DETECTED, memory_mb: 15_980 }, 'memory')).toBe('15.61');
    expect(draftText(DETECTED, 'screen')).toBe('1920 x 1080');
  });

  it('puts one adapter per line and leaves unknown parts empty', () => {
    expect(draftText({ ...DETECTED, gpu_names: ['A', 'B'] }, 'gpu')).toBe('A\nB');
    expect(draftText(NO_HARDWARE, 'cpu')).toBe('');
    expect(draftText(NO_HARDWARE, 'threads')).toBe('');
  });
});

describe('turning what the player typed into a correction', () => {
  it('sets one part and keeps the other corrections', () => {
    const before = { ...NO_HARDWARE, cpu_name: 'Mi CPU' };
    expect(corrected(withCorrection(before, 'threads', ' 8 '))).toEqual({ ...before, cpu_threads: 8 });
  });

  it('converts gigabytes to megabytes, with a comma or a dot', () => {
    expect(corrected(withCorrection(NO_HARDWARE, 'memory', '16')).memory_mb).toBe(16_384);
    expect(corrected(withCorrection(NO_HARDWARE, 'memory', '7,5')).memory_mb).toBe(7680);
    expect(corrected(withCorrection(NO_HARDWARE, 'memory', '7.5')).memory_mb).toBe(7680);
  });

  it('clears the correction of a part when the text is empty', () => {
    const before = { ...NO_HARDWARE, cpu_threads: 8, gpu_names: ['A'], screen: { width: 1, height: 1 } };
    expect(corrected(withCorrection(before, 'threads', '')).cpu_threads).toBeNull();
    expect(corrected(withCorrection(before, 'gpu', '  ')).gpu_names).toEqual([]);
    expect(corrected(withCorrection(before, 'screen', '')).screen).toBeNull();
    expect(corrected(withCorrection(before, 'threads', '')).gpu_names).toEqual(['A']);
  });

  it('splits adapters by line and drops empty lines', () => {
    expect(corrected(withCorrection(NO_HARDWARE, 'gpu', 'RTX 3060\n\n Intel UHD \n')).gpu_names).toEqual(['RTX 3060', 'Intel UHD']);
  });

  it('reads the screen with x, X or × and any spaces', () => {
    for (const text of ['1920x1080', '1920 X 1080', '1920 × 1080']) {
      expect(corrected(withCorrection(NO_HARDWARE, 'screen', text)).screen).toEqual({ width: 1920, height: 1080 });
    }
  });

  it('picks the disk kind and treats anything else as unknown', () => {
    expect(corrected(withCorrection(NO_HARDWARE, 'disk', 'hdd')).disk).toBe('hdd');
    expect(corrected(withCorrection(NO_HARDWARE, 'disk', '')).disk).toBeNull();
  });

  it('refuses text that is not a number, with an example to show', () => {
    expect(withCorrection(NO_HARDWARE, 'threads', 'ocho')).toEqual({ ok: false, code: 'my_pc.error.not_a_number', example: '8' });
    expect(withCorrection(NO_HARDWARE, 'threads', '-4').ok).toBe(false);
    expect(withCorrection(NO_HARDWARE, 'memory', '16 GB')).toMatchObject({ ok: false, code: 'my_pc.error.not_a_number' });
  });

  it('refuses a screen that is not two numbers', () => {
    for (const text of ['1920', '1920 x', 'ancho x alto', '1 x 2 x 3']) {
      expect(withCorrection(NO_HARDWARE, 'screen', text)).toMatchObject({ ok: false, code: 'my_pc.error.screen_format' });
    }
  });

  it('does not change the corrections it was given', () => {
    const before = { ...NO_HARDWARE, gpu_names: ['A'] };
    withCorrection(before, 'gpu', 'B');
    expect(before.gpu_names).toEqual(['A']);
  });
});
