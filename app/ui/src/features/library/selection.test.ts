import { describe, expect, it } from 'vitest';

import type { InstanceDto, InstanceEntryDto } from '../../lib/api';
import { chooseSelection, entryId, posterColorNumber } from './selection';

function ok(id: string): InstanceEntryDto {
  const instance: InstanceDto = {
    id, name: id, version: '1.21.4', loader: 'vanilla', loader_version: null, memory_mb: 2048, jvm_arguments: [], display: { mode: 'game_default' }, created_at: 0, last_played: null,
  };
  return { status: 'ok', instance };
}

const broken: InstanceEntryDto = { status: 'broken', id: 'dead', error: { code: 'instance.corrupt', params: {} } };

describe('entryId', () => {
  it('reads the id of a healthy and of a damaged entry', () => {
    expect(entryId(ok('a'))).toBe('a');
    expect(entryId(broken)).toBe('dead');
  });
});

describe('chooseSelection', () => {
  const entries = [ok('a'), ok('b'), broken];

  it('prefers the entry that was just created', () => {
    expect(chooseSelection(entries, 'a', 'b')).toBe('b');
  });

  it('keeps the previous selection when it is still there', () => {
    expect(chooseSelection(entries, 'b')).toBe('b');
  });

  it('falls back to the first entry when the selected one disappeared', () => {
    expect(chooseSelection(entries, 'gone')).toBe('a');
  });

  it('can select a damaged entry', () => {
    expect(chooseSelection([broken], null)).toBe('dead');
  });

  it('selects nothing in an empty list', () => {
    expect(chooseSelection([], 'a')).toBeNull();
  });
});

describe('posterColorNumber', () => {
  it('is always the same for the same id and stays between 1 and 8', () => {
    for (const id of ['3f9a0c1d2e4b5a69', '7b1e2d3c4f5a6b7c', '', 'ñandú']) {
      const color = posterColorNumber(id);
      expect(color).toBe(posterColorNumber(id));
      expect(color).toBeGreaterThanOrEqual(1);
      expect(color).toBeLessThanOrEqual(8);
    }
  });

  it('spreads different ids over several colours', () => {
    const colors = new Set(Array.from({ length: 40 }, (_, index) => posterColorNumber(`id-${index}`)));
    expect(colors.size).toBeGreaterThan(4);
  });
});
