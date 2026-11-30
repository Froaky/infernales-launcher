import type { VersionKindDto } from '../../lib/api';

/** The groups of versions the player can browse. */
export type VersionFilter = 'stable' | 'snapshots' | 'old';

/** The groups in the order they are offered; stable is the default. */
export const VERSION_FILTERS: readonly VersionFilter[] = ['stable', 'snapshots', 'old'];

const KINDS_BY_FILTER: Readonly<Record<VersionFilter, readonly VersionKindDto[]>> = {
  stable: ['release'],
  snapshots: ['snapshot'],
  old: ['old_beta', 'old_alpha'],
};

/** The release channels the core must list for a group. */
export function kindsFor(filter: VersionFilter): readonly VersionKindDto[] {
  return KINDS_BY_FILTER[filter];
}

/** Which rows of a long list are drawn: the visible ones plus a few around them. */
export interface RowWindow {
  readonly start: number;
  /** One past the last row drawn. */
  readonly end: number;
}

const DEFAULT_OVERSCAN = 6;

/**
 * The rows to draw for a scrolled box. Everything else is replaced by empty space, so a list
 * of hundreds of versions costs the same as a list of ten.
 */
export function visibleWindow(
  scrollTop: number,
  viewportHeight: number,
  rowHeight: number,
  count: number,
  overscan: number = DEFAULT_OVERSCAN,
): RowWindow {
  const first = Math.floor(Math.max(0, scrollTop) / rowHeight);
  const last = Math.ceil((Math.max(0, scrollTop) + viewportHeight) / rowHeight);
  return { start: Math.max(0, first - overscan), end: Math.min(count, last + overscan) };
}

/** A key that moves the selection in the list. */
export type NavigationKey = 'ArrowUp' | 'ArrowDown' | 'Home' | 'End' | 'PageUp' | 'PageDown';

/** Whether `key` moves the selection. */
export function isNavigationKey(key: string): key is NavigationKey {
  return ['ArrowUp', 'ArrowDown', 'Home', 'End', 'PageUp', 'PageDown'].includes(key);
}

/** The index selected after pressing `key`; `current` is -1 when nothing is selected yet. */
export function moveSelection(current: number, count: number, key: NavigationKey, pageSize: number): number {
  if (count === 0) return -1;
  const target = {
    ArrowUp: current - 1,
    ArrowDown: current + 1,
    Home: 0,
    End: count - 1,
    PageUp: current - pageSize,
    PageDown: current + pageSize,
  }[key];
  return Math.min(count - 1, Math.max(0, target));
}

/** The scroll position that keeps row `index` fully visible, changing it as little as possible. */
export function scrollTopToReveal(
  index: number,
  scrollTop: number,
  viewportHeight: number,
  rowHeight: number,
): number {
  const rowTop = index * rowHeight;
  if (rowTop < scrollTop) return rowTop;
  const rowBottom = rowTop + rowHeight;
  return rowBottom > scrollTop + viewportHeight ? rowBottom - viewportHeight : scrollTop;
}
