import { describe, expect, it } from 'vitest';

import { isNavigationKey, kindsFor, moveSelection, scrollTopToReveal, visibleWindow } from './version-list';

describe('kindsFor', () => {
  it('maps each group to the channels the core lists', () => {
    expect(kindsFor('stable')).toEqual(['release']);
    expect(kindsFor('snapshots')).toEqual(['snapshot']);
    expect(kindsFor('old')).toEqual(['old_beta', 'old_alpha']);
  });
});

describe('visibleWindow', () => {
  it('draws only the rows in view plus the overscan, out of hundreds', () => {
    const window = visibleWindow(0, 220, 44, 900, 4);
    expect(window).toEqual({ start: 0, end: 9 });
    expect(window.end - window.start).toBeLessThan(20);
  });

  it('follows the scroll position', () => {
    expect(visibleWindow(4400, 220, 44, 900, 4)).toEqual({ start: 96, end: 109 });
  });

  it('never goes past the end of a short list', () => {
    expect(visibleWindow(0, 220, 44, 3, 6)).toEqual({ start: 0, end: 3 });
  });

  it('draws nothing for an empty list', () => {
    expect(visibleWindow(0, 220, 44, 0)).toEqual({ start: 0, end: 0 });
  });
});

describe('moveSelection', () => {
  it('moves one row with the arrows and stops at the ends', () => {
    expect(moveSelection(2, 10, 'ArrowDown', 5)).toBe(3);
    expect(moveSelection(0, 10, 'ArrowUp', 5)).toBe(0);
    expect(moveSelection(9, 10, 'ArrowDown', 5)).toBe(9);
  });

  it('starts at the first row when nothing is selected', () => {
    expect(moveSelection(-1, 10, 'ArrowDown', 5)).toBe(0);
  });

  it('jumps with Home, End and the page keys', () => {
    expect(moveSelection(4, 100, 'Home', 5)).toBe(0);
    expect(moveSelection(4, 100, 'End', 5)).toBe(99);
    expect(moveSelection(4, 100, 'PageDown', 5)).toBe(9);
    expect(moveSelection(4, 100, 'PageUp', 5)).toBe(0);
  });

  it('selects nothing in an empty list', () => {
    expect(moveSelection(-1, 0, 'ArrowDown', 5)).toBe(-1);
  });
});

describe('scrollTopToReveal', () => {
  it('does not scroll when the row is already visible', () => {
    expect(scrollTopToReveal(2, 0, 220, 44)).toBe(0);
  });

  it('scrolls up to a row above the view', () => {
    expect(scrollTopToReveal(1, 400, 220, 44)).toBe(44);
  });

  it('scrolls down just enough to show a row below the view', () => {
    expect(scrollTopToReveal(10, 0, 220, 44)).toBe(264);
  });
});

describe('isNavigationKey', () => {
  it('recognises the keys that move the selection', () => {
    expect(isNavigationKey('ArrowDown')).toBe(true);
    expect(isNavigationKey('a')).toBe(false);
  });
});
