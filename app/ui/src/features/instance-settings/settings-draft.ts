import type { InstanceDto, InstanceLimitsDto, InstanceSettingsDto, UiError } from '../../lib/api';

/** Which kind of window the player picked. */
export type DisplayChoice = 'game_default' | 'window' | 'fullscreen';

/**
 * The instance settings as the player edits them: text where the player types text, so a half
 * typed number is never lost. Pure data; the rules live in the core.
 */
export interface SettingsDraft {
  readonly memoryMb: number;
  /** One JVM argument per line. */
  readonly argumentsText: string;
  readonly display: DisplayChoice;
  readonly widthText: string;
  readonly heightText: string;
}

/** The size proposed the first time the player picks a window. */
export const SUGGESTED_WINDOW = { width: 1280, height: 720 } as const;

/** The step of the memory slider, in megabytes. */
export const MEMORY_STEP_MB = 256;

/** The field of the form an error belongs to; `general` has none (busy instance, disk). */
export type SettingsField = 'memory' | 'arguments' | 'display' | 'general';

/** The draft that shows what `instance` has saved. */
export function draftFromInstance(instance: InstanceDto): SettingsDraft {
  const display = instance.display;
  return {
    memoryMb: instance.memory_mb,
    argumentsText: instance.jvm_arguments.join('\n'),
    display: display.mode,
    widthText: String(display.mode === 'window' ? display.width : SUGGESTED_WINDOW.width),
    heightText: String(display.mode === 'window' ? display.height : SUGGESTED_WINDOW.height),
  };
}

/** The arguments typed one per line: trimmed, with blank lines left out. */
export function parseArguments(text: string): string[] {
  return text
    .split(/\r?\n/)
    .map((line) => line.trim())
    .filter((line) => line !== '');
}

/** A whole number from what was typed, or `null` when it is not one. */
export function parseWholeNumber(text: string): number | null {
  const trimmed = text.trim();
  return /^\d+$/.test(trimmed) ? Number(trimmed) : null;
}

/** What `draftToSettings` returns: the settings to send, or the reason they cannot be built. */
export type DraftResult =
  | { readonly ok: true; readonly settings: InstanceSettingsDto }
  | { readonly ok: false; readonly error: UiError; readonly field: SettingsField };

/**
 * Builds what `update_instance_settings` takes. Only text that is not a number can fail
 * here (the core would never see it); every other rule is the core's, so its error is shown.
 * @param limits Only used to word the error of a window side that is not a number.
 */
export function draftToSettings(draft: SettingsDraft, limits: InstanceLimitsDto | null): DraftResult {
  const jvm_arguments = parseArguments(draft.argumentsText);
  if (draft.display !== 'window') {
    const display = draft.display === 'fullscreen' ? ({ mode: 'fullscreen' } as const) : ({ mode: 'game_default' } as const);
    return { ok: true, settings: { memory_mb: draft.memoryMb, jvm_arguments, display } };
  }
  const width = parseWholeNumber(draft.widthText);
  const height = parseWholeNumber(draft.heightText);
  if (width === null || height === null) {
    const params = {
      min: String(limits?.min_window_side ?? ''),
      max: String(limits?.max_window_side ?? ''),
    };
    return { ok: false, field: 'display', error: { code: 'instance.invalid_resolution', params } };
  }
  return { ok: true, settings: { memory_mb: draft.memoryMb, jvm_arguments, display: { mode: 'window', width, height } } };
}

/** Whether the draft differs from what `instance` has saved. */
export function isDraftChanged(draft: SettingsDraft, instance: InstanceDto): boolean {
  const result = draftToSettings(draft, null);
  if (!result.ok) return true;
  const saved = instance;
  const { settings } = result;
  return (
    settings.memory_mb !== saved.memory_mb ||
    settings.jvm_arguments.join('\n') !== saved.jvm_arguments.join('\n') ||
    JSON.stringify(settings.display) !== JSON.stringify(saved.display)
  );
}

/** Which field of the form an error code belongs to. */
export function settingsErrorField(code: string): SettingsField {
  if (code === 'instance.invalid_memory' || code === 'instance.memory_above_computer') return 'memory';
  if (code.startsWith('instance.jvm_')) return 'arguments';
  if (code === 'instance.invalid_resolution') return 'display';
  return 'general';
}

/** Where the recommended memory sits on the slider, from 0 to 100 (for its marker). */
export function markerPercent(recommendedMb: number, limits: Pick<InstanceLimitsDto, 'min_memory_mb' | 'max_memory_mb'>): number {
  const span = limits.max_memory_mb - limits.min_memory_mb;
  if (span <= 0) return 0;
  return Math.min(100, Math.max(0, ((recommendedMb - limits.min_memory_mb) / span) * 100));
}
