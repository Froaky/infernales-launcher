import { describe, expect, it } from 'vitest';

import { formatMegabytes, formatMemory, formatTimeAgo, formatCount, formatSize } from './format';

describe('formatMemory', () => {
  it('shows gigabytes from 1024 MB up', () => {
    expect(formatMemory(4096, 'en')).toBe('4 GB');
    expect(formatMemory(1536, 'en')).toBe('1.5 GB');
  });

  it('shows megabytes below a gigabyte', () => {
    expect(formatMemory(512, 'en')).toBe('512 MB');
  });

  it('uses the decimal comma in Spanish', () => {
    expect(formatMemory(1536, 'es')).toBe('1,5 GB');
  });
});

describe('formatMegabytes', () => {
  it('converts bytes to megabytes with one decimal', () => {
    expect(formatMegabytes(5 * 1024 * 1024, 'en')).toBe('5.0 MB');
  });
});

describe('formatTimeAgo', () => {
  const NOW = 1_000_000;

  it('says yesterday for a day ago', () => {
    expect(formatTimeAgo(NOW - 86_400, NOW, 'en')).toBe('yesterday');
  });

  it('counts hours below a day', () => {
    expect(formatTimeAgo(NOW - 2 * 3600, NOW, 'en')).toBe('2 hours ago');
  });

  it('counts weeks and months for older dates', () => {
    expect(formatTimeAgo(NOW - 21 * 86_400, NOW, 'en')).toBe('3 weeks ago');
    expect(formatTimeAgo(NOW - 65 * 86_400, NOW, 'en')).toBe('2 months ago');
  });

  it('never shows a future time for a clock that is slightly off', () => {
    expect(formatTimeAgo(NOW + 500, NOW, 'en')).toBe('now');
  });

  it('speaks Spanish', () => {
    expect(formatTimeAgo(NOW - 86_400, NOW, 'es')).toBe('ayer');
  });
});

describe('formatSize', () => {
  it('uses kilobytes below a megabyte and megabytes from there', () => {
    expect(formatSize(350_000, 'en')).toBe('342 KB');
    expect(formatSize(10, 'en')).toBe('1 KB');
    expect(formatSize(1_258_291, 'en')).toBe('1.2 MB');
    expect(formatSize(1_258_291, 'es')).toBe('1,2 MB');
  });
});

describe('formatCount', () => {
  it('shortens big numbers in the language of the interface', () => {
    expect(formatCount(54_000_000, 'en')).toBe('54M');
    expect(formatCount(950, 'en')).toBe('950');
    expect(formatCount(12_000, 'es')).toBe('12 mil');
  });
});
