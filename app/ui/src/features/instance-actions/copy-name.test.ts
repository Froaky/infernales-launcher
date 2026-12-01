import { describe, expect, it } from 'vitest';

import { suggestCopyName } from './copy-name';

describe('suggestCopyName', () => {
  it('appends the suffix when it fits', () => {
    expect(suggestCopyName('Survival', ' (copy)', 32)).toBe('Survival (copy)');
  });

  it('shortens the name, never the suffix, to stay within the limit', () => {
    const suggested = suggestCopyName('A'.repeat(32), ' (copy)', 32);
    expect([...suggested]).toHaveLength(32);
    expect(suggested.endsWith(' (copy)')).toBe(true);
  });

  it('counts characters, not UTF-16 units', () => {
    const suggested = suggestCopyName('🔥'.repeat(32), ' (copy)', 32);
    expect([...suggested]).toHaveLength(32);
  });

  it('trims the spaces left at the cut', () => {
    expect(suggestCopyName('Hello   world', ' (copy)', 12)).toBe('Hello (copy)');
  });
});
