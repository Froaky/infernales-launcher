/**
 * The rules of "Mi PC" in the simulated core: the class of a computer and the recommended value
 * of every setting. A small copy of the real rules (`launcher-domain::tuning`), enough to show the
 * screen with believable answers. Development only; never in a production build.
 */
import type { HardwareDto } from '../generated/HardwareDto';
import type { PcTierDto } from '../generated/PcTierDto';
import type { ReasonDto } from '../generated/ReasonDto';
import type { SettingDto } from '../generated/SettingDto';
import type { SettingValueDto } from '../generated/SettingValueDto';
import type { TierFactorDto } from '../generated/TierFactorDto';

const TIERS: readonly PcTierDto[] = ['basic', 'medium', 'high'];
const MB_PER_GB = 1024;
const MEMORY_STEP_MB = 256;
/** Memory the game gets in each class, never more than half of the computer's memory. */
const MEMORY_BY_TIER: Record<PcTierDto, number> = { basic: 2048, medium: 4096, high: 6144 };
const RENDER_DISTANCE: Record<PcTierDto, number> = { basic: 8, medium: 12, high: 16 };
const FRAMES_PER_SECOND: Record<PcTierDto, number> = { basic: 60, medium: 120, high: 260 };
const COLLECTOR_ARGUMENTS = ['-XX:+UseG1GC', '-XX:MaxGCPauseMillis=50'] as const;
/** The recipe of performance mods; the same id the real core offers. */
export const PERFORMANCE_RECIPE = 'smooth-performance';

/** The settings in the order the core lists them. */
export const SETTINGS: readonly SettingDto[] = [
  'memory', 'jvm_arguments', 'render_distance', 'max_fps', 'particles', 'graphics_mode', 'performance_mods',
];

const reason = (key: string, params: Record<string, string> = {}): ReasonDto => ({ key, params });
const lowest = (a: PcTierDto, b: PcTierDto): PcTierDto => (TIERS.indexOf(a) <= TIERS.indexOf(b) ? a : b);

/** The detected parts with the corrections of the player on top. */
export function effectiveHardware(detected: HardwareDto, corrections: HardwareDto): HardwareDto {
  return {
    cpu_name: corrections.cpu_name ?? detected.cpu_name,
    cpu_threads: corrections.cpu_threads ?? detected.cpu_threads,
    memory_mb: corrections.memory_mb ?? detected.memory_mb,
    gpu_names: corrections.gpu_names.length > 0 ? corrections.gpu_names : detected.gpu_names,
    disk: corrections.disk ?? detected.disk,
    screen: corrections.screen ?? detected.screen,
  };
}

function gpuFactor(gpu: string | undefined): TierFactorDto {
  if (gpu === undefined) return { subject: 'gpu', allows_up_to: 'basic', reason: reason('tuning.tier.gpu_unknown') };
  if (/rtx\s*(3[06-9]|4)\d{2}|rx\s*6[6-9]00/i.test(gpu)) return { subject: 'gpu', allows_up_to: 'high', reason: reason('tuning.tier.gpu_high', { gpu }) };
  if (/gtx\s*1[06]\d{2}|rtx\s*3050|rx\s*580/i.test(gpu)) return { subject: 'gpu', allows_up_to: 'medium', reason: reason('tuning.tier.gpu_mid', { gpu }) };
  if (/uhd|iris|vega|intel/i.test(gpu)) return { subject: 'gpu', allows_up_to: 'basic', reason: reason('tuning.tier.gpu_integrated', { gpu }) };
  return { subject: 'gpu', allows_up_to: 'basic', reason: reason('tuning.tier.gpu_unrecognised', { gpu }) };
}

function memoryFactor(memoryMb: number | null): TierFactorDto {
  if (memoryMb === null) return { subject: 'memory', allows_up_to: 'high', reason: reason('tuning.tier.memory_unknown') };
  const memory_gb = String(Math.round(memoryMb / MB_PER_GB));
  if (memoryMb < 6 * MB_PER_GB) return { subject: 'memory', allows_up_to: 'basic', reason: reason('tuning.tier.memory_low', { memory_gb }) };
  if (memoryMb < 11 * MB_PER_GB) return { subject: 'memory', allows_up_to: 'medium', reason: reason('tuning.tier.memory_medium', { memory_gb }) };
  return { subject: 'memory', allows_up_to: 'high', reason: reason('tuning.tier.memory_high', { memory_gb }) };
}

function coresFactor(threads: number | null): TierFactorDto {
  if (threads === null) return { subject: 'cores', allows_up_to: 'high', reason: reason('tuning.tier.cores_unknown') };
  const params = { threads: String(threads) };
  if (threads < 4) return { subject: 'cores', allows_up_to: 'basic', reason: reason('tuning.tier.cores_low', params) };
  if (threads < 8) return { subject: 'cores', allows_up_to: 'medium', reason: reason('tuning.tier.cores_medium', params) };
  return { subject: 'cores', allows_up_to: 'high', reason: reason('tuning.tier.cores_high', params) };
}

/** The class of the computer: the weakest part that is known decides. */
export function assess(hardware: HardwareDto): { tier: PcTierDto; factors: TierFactorDto[] } {
  const factors = [gpuFactor(hardware.gpu_names[0]), memoryFactor(hardware.memory_mb), coresFactor(hardware.cpu_threads)];
  return { tier: factors.map((factor) => factor.allows_up_to).reduce(lowest, 'high'), factors };
}

/** The settings of an instance the rules read and the screen shows. */
export interface TuningState {
  memory_mb: number;
  jvm_arguments: string[];
  /** The keys of `options.txt`; `null` when the game never wrote the file. */
  options: {
    render_distance: number;
    max_fps: number;
    particles: 'all' | 'decreased' | 'minimal';
    graphics: 'fast' | 'fancy' | 'fabulous';
  } | null;
}

function memoryRow(tier: PcTierDto, hardware: HardwareDto): { value: SettingValueDto; reason: ReasonDto } {
  const ramMb = hardware.memory_mb;
  const halfOfRam = ramMb === null ? Number.POSITIVE_INFINITY : Math.floor(ramMb / 2 / MEMORY_STEP_MB) * MEMORY_STEP_MB;
  const value = Math.min(MEMORY_BY_TIER[tier], halfOfRam);
  const why =
    ramMb === null ? reason('tuning.reason.memory.unknown_ram')
    : value < MEMORY_BY_TIER[tier] ? reason('tuning.reason.memory.limited_by_ram', { memory_gb: String(Math.round(ramMb / MB_PER_GB)) })
    : reason(`tuning.reason.memory.${tier}`);
  return { value: { kind: 'megabytes', value }, reason: why };
}

/** The recommended value of every setting for a class of computer. */
export function recommendedValues(
  tier: PcTierDto,
  hardware: HardwareDto,
  state: TuningState,
): Record<SettingDto, { value: SettingValueDto; reason: ReasonDto }> {
  const isBasic = tier === 'basic';
  return {
    memory: memoryRow(tier, hardware),
    jvm_arguments: {
      value: { kind: 'jvm_arguments', value: [...new Set([...state.jvm_arguments, ...COLLECTOR_ARGUMENTS])] },
      reason: reason('tuning.reason.jvm_arguments.collector'),
    },
    render_distance: { value: { kind: 'chunks', value: RENDER_DISTANCE[tier] }, reason: reason(`tuning.reason.render_distance.${tier}`) },
    max_fps: { value: { kind: 'frames_per_second', value: FRAMES_PER_SECOND[tier] }, reason: reason(`tuning.reason.max_fps.${tier}`) },
    particles: {
      value: { kind: 'particles', value: isBasic ? 'decreased' : 'all' },
      reason: reason(isBasic ? 'tuning.reason.particles.basic' : 'tuning.reason.particles.all'),
    },
    graphics_mode: {
      value: { kind: 'graphics', value: isBasic ? 'fast' : 'fancy' },
      reason: reason(isBasic ? 'tuning.reason.graphics_mode.basic' : 'tuning.reason.graphics_mode.fancy'),
    },
    performance_mods: { value: { kind: 'mod_recipe', value: PERFORMANCE_RECIPE }, reason: reason(`tuning.reason.performance_mods.${tier}`) },
  };
}

/** What the instance has now for a setting; `null` when it has no value yet. */
export function currentValue(setting: SettingDto, state: TuningState): SettingValueDto | null {
  const { options } = state;
  switch (setting) {
    case 'memory': return { kind: 'megabytes', value: state.memory_mb };
    case 'jvm_arguments': return { kind: 'jvm_arguments', value: state.jvm_arguments };
    case 'render_distance': return options ? { kind: 'chunks', value: options.render_distance } : null;
    case 'max_fps': return options ? { kind: 'frames_per_second', value: options.max_fps } : null;
    case 'particles': return options ? { kind: 'particles', value: options.particles } : null;
    case 'graphics_mode': return options ? { kind: 'graphics', value: options.graphics } : null;
    case 'performance_mods': return null;
  }
}
