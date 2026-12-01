import { describe, expect, it } from 'vitest';

import type { InstanceDto } from '../../lib/api';
import {
  draftFromInstance,
  draftToSettings,
  isDraftChanged,
  markerPercent,
  parseArguments,
  parseWholeNumber,
  settingsErrorField,
} from './settings-draft';

const INSTANCE: InstanceDto = {
  id: 'abc', name: 'Survival', version: '1.20.1', loader: 'vanilla', loader_version: null, memory_mb: 4096,
  jvm_arguments: ['-XX:+UseG1GC', '-Dfoo=a b'], display: { mode: 'game_default' }, created_at: 0, last_played: null,
};

describe('settings draft', () => {
  it('shows one argument per line and proposes a window size', () => {
    const draft = draftFromInstance(INSTANCE);
    expect(draft.argumentsText).toBe('-XX:+UseG1GC\n-Dfoo=a b');
    expect(draft).toMatchObject({ display: 'game_default', widthText: '1280', heightText: '720', memoryMb: 4096 });
  });

  it('keeps the saved window size', () => {
    const draft = draftFromInstance({ ...INSTANCE, display: { mode: 'window', width: 800, height: 600 } });
    expect(draft).toMatchObject({ display: 'window', widthText: '800', heightText: '600' });
  });

  it('splits arguments by line, trims them and skips blank lines', () => {
    expect(parseArguments(' -A \r\n\n  -B=1  \n')).toEqual(['-A', '-B=1']);
    expect(parseArguments('')).toEqual([]);
  });

  it('keeps an argument with a space inside as one argument', () => {
    expect(parseArguments('-Dname=a b')).toEqual(['-Dname=a b']);
  });

  it('accepts only whole numbers', () => {
    expect(parseWholeNumber(' 1280 ')).toBe(1280);
    expect(parseWholeNumber('12.5')).toBeNull();
    expect(parseWholeNumber('-3')).toBeNull();
    expect(parseWholeNumber('')).toBeNull();
    expect(parseWholeNumber('abc')).toBeNull();
  });

  it('builds the three kinds of display', () => {
    const base = draftFromInstance(INSTANCE);
    expect(draftToSettings({ ...base, display: 'fullscreen' }, null)).toMatchObject({ ok: true, settings: { display: { mode: 'fullscreen' } } });
    expect(draftToSettings(base, null)).toMatchObject({ ok: true, settings: { display: { mode: 'game_default' } } });
    expect(draftToSettings({ ...base, display: 'window', widthText: '900', heightText: '500' }, null)).toMatchObject({
      ok: true, settings: { display: { mode: 'window', width: 900, height: 500 } },
    });
  });

  it('reports a window side that is not a number like the core does', () => {
    const base = draftFromInstance(INSTANCE);
    const result = draftToSettings({ ...base, display: 'window', widthText: 'wide' }, null);
    expect(result).toMatchObject({ ok: false, field: 'display', error: { code: 'instance.invalid_resolution' } });
  });

  it('ignores a hidden window size when the display is not a window', () => {
    const base = draftFromInstance(INSTANCE);
    expect(draftToSettings({ ...base, widthText: 'garbage' }, null).ok).toBe(true);
  });

  it('notices changes in every part', () => {
    const base = draftFromInstance(INSTANCE);
    expect(isDraftChanged(base, INSTANCE)).toBe(false);
    expect(isDraftChanged({ ...base, memoryMb: 2048 }, INSTANCE)).toBe(true);
    expect(isDraftChanged({ ...base, argumentsText: '-A' }, INSTANCE)).toBe(true);
    expect(isDraftChanged({ ...base, display: 'fullscreen' }, INSTANCE)).toBe(true);
    expect(isDraftChanged({ ...base, argumentsText: `${base.argumentsText}\n\n` }, INSTANCE)).toBe(false);
  });

  it('assigns each core error to its field', () => {
    expect(settingsErrorField('instance.memory_above_computer')).toBe('memory');
    expect(settingsErrorField('instance.invalid_memory')).toBe('memory');
    expect(settingsErrorField('instance.jvm_argument_memory')).toBe('arguments');
    expect(settingsErrorField('instance.jvm_too_many_arguments')).toBe('arguments');
    expect(settingsErrorField('instance.invalid_resolution')).toBe('display');
    expect(settingsErrorField('operation.already_running')).toBe('general');
  });

  it('places the recommended memory on the slider', () => {
    expect(markerPercent(2560, { min_memory_mb: 512, max_memory_mb: 4608 })).toBe(50);
    expect(markerPercent(100, { min_memory_mb: 512, max_memory_mb: 4608 })).toBe(0);
    expect(markerPercent(99999, { min_memory_mb: 512, max_memory_mb: 4608 })).toBe(100);
    expect(markerPercent(512, { min_memory_mb: 512, max_memory_mb: 512 })).toBe(0);
  });
});
