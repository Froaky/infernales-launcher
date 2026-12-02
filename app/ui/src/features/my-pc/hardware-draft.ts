import type { DiskKindDto, HardwareDto, ScreenDto } from '../../lib/api';

/** The parts of the computer the player can correct by hand. */
export const HARDWARE_FIELDS = ['cpu', 'threads', 'memory', 'gpu', 'disk', 'screen'] as const;

/** One of the parts of {@link HARDWARE_FIELDS}. */
export type HardwareField = (typeof HARDWARE_FIELDS)[number];

const MB_PER_GB = 1024;
const SCREEN_SEPARATOR = /\s*[x×*]\s*/i;

/** A correction typed by the player: either the new correction, or the code of what is wrong with the text. */
export type DraftResult =
  | { readonly ok: true; readonly correction: HardwareDto }
  | { readonly ok: false; readonly code: 'my_pc.error.not_a_number' | 'my_pc.error.screen_format'; readonly example: string };

/** No part known: what a clean list of corrections looks like. */
export const NO_HARDWARE: HardwareDto = { cpu_name: null, cpu_threads: null, memory_mb: null, gpu_names: [], disk: null, screen: null };

/** Whether `field` has a value in `hardware`. */
export function isKnown(hardware: HardwareDto, field: HardwareField): boolean {
  switch (field) {
    case 'cpu': return hardware.cpu_name !== null;
    case 'threads': return hardware.cpu_threads !== null;
    case 'memory': return hardware.memory_mb !== null;
    case 'gpu': return hardware.gpu_names.length > 0;
    case 'disk': return hardware.disk !== null;
    case 'screen': return hardware.screen !== null;
  }
}

/** Where the value of a part comes from, so the screen can mark it. */
export type HardwareSource = 'corrected' | 'detected' | 'missing';

/** `corrected` when the player set it by hand, `detected` when it was read, else `missing`. */
export function sourceOf(report: { detected: HardwareDto; corrections: HardwareDto }, field: HardwareField): HardwareSource {
  if (isKnown(report.corrections, field)) return 'corrected';
  return isKnown(report.detected, field) ? 'detected' : 'missing';
}

/** Gigabytes as the player writes them (`16`, `15.5`), without trailing zeros. */
function toGigabytesText(megabytes: number): string {
  return String(Math.round((megabytes / MB_PER_GB) * 100) / 100);
}

/** What the text box of `field` starts with: the current value of the part, or nothing. */
export function draftText(hardware: HardwareDto, field: HardwareField): string {
  switch (field) {
    case 'cpu': return hardware.cpu_name ?? '';
    case 'threads': return hardware.cpu_threads === null ? '' : String(hardware.cpu_threads);
    case 'memory': return hardware.memory_mb === null ? '' : toGigabytesText(hardware.memory_mb);
    case 'gpu': return hardware.gpu_names.join('\n');
    case 'disk': return hardware.disk ?? '';
    case 'screen': return hardware.screen === null ? '' : `${hardware.screen.width} x ${hardware.screen.height}`;
  }
}

/** A whole number, or `null` when the text is anything else. */
function parseWhole(text: string): number | null {
  return /^\d+$/.test(text) ? Number(text) : null;
}

/** Gigabytes with an optional decimal part (a comma works too) as megabytes, or `null`. */
function parseGigabytes(text: string): number | null {
  if (!/^\d+([.,]\d+)?$/.test(text)) return null;
  return Math.round(Number(text.replace(',', '.')) * MB_PER_GB);
}

function parseScreen(text: string): ScreenDto | null {
  const sides = text.split(SCREEN_SEPARATOR).map(parseWhole);
  const [width, height] = sides;
  return sides.length === 2 && width !== null && width !== undefined && height !== null && height !== undefined ? { width, height } : null;
}

const NOT_A_NUMBER = (example: string): DraftResult => ({ ok: false, code: 'my_pc.error.not_a_number', example });

/**
 * The corrections after the player wrote `text` for `field`. An empty text clears the correction
 * of that part (the detected value is used again); the rest of the corrections stay. The core
 * validates ranges and lengths; this only turns the text into what the contract sends.
 */
export function withCorrection(corrections: HardwareDto, field: HardwareField, text: string): DraftResult {
  const value = text.trim();
  const base: HardwareDto = { ...corrections, gpu_names: [...corrections.gpu_names] };
  const done = (change: Partial<HardwareDto>): DraftResult => ({ ok: true, correction: { ...base, ...change } });
  switch (field) {
    case 'cpu': return done({ cpu_name: value === '' ? null : value });
    case 'threads': {
      const threads = value === '' ? null : parseWhole(value);
      return value !== '' && threads === null ? NOT_A_NUMBER('8') : done({ cpu_threads: threads });
    }
    case 'memory': {
      const memory = value === '' ? null : parseGigabytes(value);
      return value !== '' && memory === null ? NOT_A_NUMBER('16') : done({ memory_mb: memory });
    }
    case 'gpu': return done({ gpu_names: value.split('\n').map((name) => name.trim()).filter((name) => name !== '') });
    case 'disk': return done({ disk: value === 'ssd' || value === 'hdd' ? (value as DiskKindDto) : null });
    case 'screen': {
      const screen = value === '' ? null : parseScreen(value);
      return value !== '' && screen === null ? { ok: false, code: 'my_pc.error.screen_format', example: '1920 x 1080' } : done({ screen });
    }
  }
}
