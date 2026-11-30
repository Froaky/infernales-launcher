import type { LogLineDto } from '../../lib/api';

/** The most lines kept per instance; the same cap the core uses for its own copy. */
export const MAX_LOG_LINES = 5000;

/** `existing` followed by `incoming`, keeping only the newest `cap` lines. */
export function appendCapped(
  existing: readonly LogLineDto[],
  incoming: readonly LogLineDto[],
  cap: number = MAX_LOG_LINES,
): LogLineDto[] {
  const all = incoming.length === 0 ? existing : [...existing, ...incoming];
  return all.length > cap ? all.slice(all.length - cap) : [...all];
}

/** The lines as plain text, one per line, for the clipboard. */
export function linesToText(lines: readonly LogLineDto[]): string {
  return lines.map((line) => line.text).join('\n');
}

/** Whether a scrolled box is at (or within `tolerance` pixels of) its end. */
export function isScrolledToEnd(
  box: { scrollTop: number; scrollHeight: number; clientHeight: number },
  tolerance = 24,
): boolean {
  return box.scrollHeight - box.scrollTop - box.clientHeight <= tolerance;
}
