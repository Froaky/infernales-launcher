import { describe, expect, it, vi } from 'vitest';

import { copyText } from './clipboard';

describe('copyText', () => {
  it('uses the asynchronous clipboard when it works', async () => {
    const writeText = vi.fn(async () => {});
    const copyWithSelection = vi.fn(() => true);
    expect(await copyText('hello', { writeText, copyWithSelection })).toBe(true);
    expect(writeText).toHaveBeenCalledWith('hello');
    expect(copyWithSelection).not.toHaveBeenCalled();
  });

  it('falls back to the selection command when the clipboard is refused', async () => {
    const writeText = vi.fn(async () => {
      throw new DOMException('denied', 'NotAllowedError');
    });
    const copyWithSelection = vi.fn(() => true);
    expect(await copyText('hello', { writeText, copyWithSelection })).toBe(true);
    expect(copyWithSelection).toHaveBeenCalledWith('hello');
  });

  it('falls back when there is no asynchronous clipboard at all', async () => {
    const copyWithSelection = vi.fn(() => true);
    expect(await copyText('hello', { writeText: null, copyWithSelection })).toBe(true);
  });

  it('reports failure when both ways fail', async () => {
    const writeText = vi.fn(async () => {
      throw new Error('no');
    });
    expect(await copyText('hello', { writeText, copyWithSelection: () => false })).toBe(false);
  });
});
