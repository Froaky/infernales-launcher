/**
 * The validation rules of the simulated core, with the same error codes and parameters the
 * Rust core reports (see `app/src-tauri/README.md`). Development only; never in a production
 * build.
 */
import type { InstanceSettingsDto } from '../generated/InstanceSettingsDto';
import type { LoaderOptionDto } from '../generated/LoaderOptionDto';
import type { UiError } from '../generated/UiError';
import { MOCK_LIMITS } from './mock-data';

/** A `UiError` with every parameter as text, as the core sends them. */
export const uiError = (code: string, params: Record<string, string> = {}): UiError => ({
  code,
  params,
});

const FORBIDDEN_NAME_CHARACTER = /[\\/:*?"<>|\u0000-\u001f]/;
const RESERVED_WINDOWS_NAME = /^(con|prn|aux|nul|com[1-9]|lpt[1-9])$/i;
/** The largest memory any computer is offered when its RAM could not be read. */
const ABSOLUTE_MAX_MEMORY_MB = 65_536;
const MEMORY_FLAG = /^-Xm[xs]/;
const CONTROL_CHARACTER = /[\u0000-\u001f\u007f-\u009f]/;

/** The loader build the simulator "picks" for any version that supports one. */
const MOCK_LOADER_BUILD = '0.20.1';

/** The mod loaders the simulated service has for `version`: Fabric from Minecraft 1.14 on. */
export function mockLoaderOptions(version: string): LoaderOptionDto[] {
  const match = /^1\.(\d+)(\.|$)/.exec(version);
  const isModern = match ? Number(match[1]) >= 14 : /^\d{2}\./.test(version);
  return isModern ? [{ loader: 'fabric', recommended_version: MOCK_LOADER_BUILD }] : [];
}

/** Checks an instance name like the core does and returns it trimmed. */
export function validateName(raw: string): string {
  const name = raw.trim();
  if (name.length === 0) throw uiError('instance.name_empty');
  if ([...name].length > MOCK_LIMITS.max_name_length) {
    throw uiError('instance.name_too_long', { max: String(MOCK_LIMITS.max_name_length) });
  }
  const forbidden = FORBIDDEN_NAME_CHARACTER.exec(name)?.[0];
  if (forbidden !== undefined) {
    throw uiError('instance.name_invalid_character', { character: forbidden });
  }
  const stem = name.split('.')[0] ?? name;
  if (name.startsWith('.') || name.endsWith('.') || RESERVED_WINDOWS_NAME.test(stem)) {
    throw uiError('instance.name_reserved');
  }
  return name;
}

/** Checks the maximum memory: the absolute range first, then what this computer can give. */
export function validateMemory(memoryMb: number): void {
  if (!Number.isInteger(memoryMb) || memoryMb < MOCK_LIMITS.min_memory_mb || memoryMb > ABSOLUTE_MAX_MEMORY_MB) {
    throw uiError('instance.invalid_memory', {
      min: String(MOCK_LIMITS.min_memory_mb),
      max: String(ABSOLUTE_MAX_MEMORY_MB),
    });
  }
  if (memoryMb > MOCK_LIMITS.max_memory_mb) {
    throw uiError('instance.memory_above_computer', { max: String(MOCK_LIMITS.max_memory_mb) });
  }
}

/** Checks the extra JVM arguments and returns them trimmed. */
export function validateJvmArguments(raw: readonly string[]): string[] {
  const accepted: string[] = [];
  for (const argument of raw) {
    if (accepted.length === MOCK_LIMITS.max_jvm_arguments) {
      throw uiError('instance.jvm_too_many_arguments', { max: String(MOCK_LIMITS.max_jvm_arguments) });
    }
    if (CONTROL_CHARACTER.test(argument)) throw uiError('instance.jvm_argument_control_character');
    const trimmed = argument.trim();
    if (trimmed.length === 0) throw uiError('instance.jvm_argument_empty');
    if ([...trimmed].length > MOCK_LIMITS.max_jvm_argument_length) {
      throw uiError('instance.jvm_argument_too_long', { max: String(MOCK_LIMITS.max_jvm_argument_length) });
    }
    if (MEMORY_FLAG.test(trimmed)) throw uiError('instance.jvm_argument_memory', { argument: trimmed });
    accepted.push(trimmed);
  }
  return accepted;
}

/** Checks the window size of `display`, when it has one. */
export function validateDisplay(display: InstanceSettingsDto['display']): void {
  if (display.mode !== 'window') return;
  const accepted = (side: number) =>
    Number.isInteger(side) && side >= MOCK_LIMITS.min_window_side && side <= MOCK_LIMITS.max_window_side;
  if (!accepted(display.width) || !accepted(display.height)) {
    throw uiError('instance.invalid_resolution', {
      min: String(MOCK_LIMITS.min_window_side),
      max: String(MOCK_LIMITS.max_window_side),
    });
  }
}
