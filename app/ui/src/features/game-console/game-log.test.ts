import { describe, expect, it } from 'vitest';

import type { LogLineDto } from '../../lib/api';
import { appendCapped, isScrolledToEnd, linesToText, MAX_LOG_LINES } from './game-log';

const line = (text: string, stream: LogLineDto['stream'] = 'stdout'): LogLineDto => ({ stream, text });

describe('appendCapped', () => {
  it('appends in order', () => {
    expect(appendCapped([line('a')], [line('b'), line('c')]).map((l) => l.text)).toEqual(['a', 'b', 'c']);
  });

  it('drops the oldest lines past the cap', () => {
    const result = appendCapped([line('a'), line('b')], [line('c'), line('d')], 3);
    expect(result.map((l) => l.text)).toEqual(['b', 'c', 'd']);
  });

  it('caps at 5000 lines by default', () => {
    const existing = Array.from({ length: MAX_LOG_LINES }, (_, i) => line(String(i)));
    const result = appendCapped(existing, [line('new')]);
    expect(result).toHaveLength(MAX_LOG_LINES);
    expect(result.at(-1)?.text).toBe('new');
    expect(result[0]?.text).toBe('1');
  });

  it('does not change the lists it was given', () => {
    const existing = [line('a')];
    appendCapped(existing, [line('b')]);
    expect(existing).toHaveLength(1);
  });
});

describe('linesToText', () => {
  it('joins the text of the lines, whatever their stream', () => {
    expect(linesToText([line('one'), line('two', 'stderr')])).toBe('one\ntwo');
  });
});

describe('isScrolledToEnd', () => {
  it('is true at the bottom and near it', () => {
    expect(isScrolledToEnd({ scrollTop: 400, scrollHeight: 600, clientHeight: 200 })).toBe(true);
    expect(isScrolledToEnd({ scrollTop: 390, scrollHeight: 600, clientHeight: 200 })).toBe(true);
  });

  it('is false once the player scrolls up', () => {
    expect(isScrolledToEnd({ scrollTop: 100, scrollHeight: 600, clientHeight: 200 })).toBe(false);
  });
});
