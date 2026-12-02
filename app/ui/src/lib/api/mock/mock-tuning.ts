/**
 * The simulated commands of "Mi PC": the computer, the recommendation of one instance, applying
 * the ticked rows with a copy and going back. Same error codes as the core (see
 * `app/src-tauri/README.md`). Development only; never in a production build.
 */
import type { Commands } from '../contract';
import type { HardwareDto } from '../generated/HardwareDto';
import type { HardwareReportDto } from '../generated/HardwareReportDto';
import type { InstanceDto } from '../generated/InstanceDto';
import type { RecommendationDto } from '../generated/RecommendationDto';
import type { SettingDto } from '../generated/SettingDto';
import type { TuningAppliedDto } from '../generated/TuningAppliedDto';
import type { TuningReportDto } from '../generated/TuningReportDto';
import { uiError as error } from './mock-rules';
import {
  assess, currentValue, effectiveHardware, PERFORMANCE_RECIPE, recommendedValues, SETTINGS, type TuningState,
} from './mock-tuning-rules';

const MAX_NAME_LENGTH = 100;
const MAX_ADAPTERS = 4;
const MAX_THREADS = 1024;
const MIN_MEMORY_MB = 256;
const MAX_MEMORY_MB = 4_194_304;
const MAX_SIDE = 32_768;

/** What "Mi PC" needs from the simulated core. */
export interface TuningHost {
  instance(id: string): InstanceDto;
  ensureIdle(id: string): void;
}

/** The computer the simulation pretends to run on: a mid-range desktop. */
const DETECTED: HardwareDto = {
  cpu_name: 'Intel Core i5-12400 (simulada)',
  cpu_threads: 12,
  memory_mb: 16_384,
  gpu_names: ['NVIDIA GeForce GTX 1650'],
  disk: 'ssd',
  screen: { width: 1920, height: 1080 },
};
const NO_CORRECTIONS: HardwareDto = { cpu_name: null, cpu_threads: null, memory_mb: null, gpu_names: [], disk: null, screen: null };

/** The `options.txt` of an instance that already ran: far from what a mid-range PC needs. */
const GAME_DEFAULTS: NonNullable<TuningState['options']> = { render_distance: 16, max_fps: 260, particles: 'all', graphics: 'fancy' };

interface Backup {
  takenAt: number;
  memory_mb: number;
  jvm_arguments: string[];
  options: TuningState['options'];
}

function isOutOfRange(value: number, min: number, max: number): boolean {
  return !Number.isInteger(value) || value < min || value > max;
}

/** Rejects a correction the core would reject, with the same code and parameters. */
function validateCorrection(correction: HardwareDto): void {
  const names = [correction.cpu_name ?? '', ...correction.gpu_names];
  if (names.some((name) => name.length > MAX_NAME_LENGTH)) throw error('hardware.invalid_name', { max: String(MAX_NAME_LENGTH) });
  if (correction.gpu_names.length > MAX_ADAPTERS) throw error('hardware.too_many_adapters', { max: String(MAX_ADAPTERS) });
  if (correction.cpu_threads !== null && isOutOfRange(correction.cpu_threads, 1, MAX_THREADS)) {
    throw error('hardware.invalid_cores', { max: String(MAX_THREADS) });
  }
  if (correction.memory_mb !== null && isOutOfRange(correction.memory_mb, MIN_MEMORY_MB, MAX_MEMORY_MB)) {
    throw error('hardware.invalid_memory', { min: String(MIN_MEMORY_MB), max: String(MAX_MEMORY_MB) });
  }
  const { screen } = correction;
  if (screen !== null && (isOutOfRange(screen.width, 1, MAX_SIDE) || isOutOfRange(screen.height, 1, MAX_SIDE))) {
    throw error('hardware.invalid_screen', { max: String(MAX_SIDE) });
  }
}

/** The computer, the settings of every instance and the copies "Deshacer" goes back to. */
export class MockTuning {
  private corrections: HardwareDto = NO_CORRECTIONS;
  private readonly options = new Map<string, TuningState['options']>();
  private readonly backups = new Map<string, Backup[]>();

  constructor(private readonly host: TuningHost) {}

  /** The handlers of the commands of "Mi PC". */
  handlers(): Pick<
    { [C in keyof Commands]: (args: Commands[C]['args']) => Commands[C]['result'] },
    'detect_hardware' | 'correct_hardware' | 'recommend_tuning' | 'apply_tuning' | 'undo_tuning'
  > {
    return {
      detect_hardware: () => this.report(),
      correct_hardware: ({ correction }) => this.correct(correction),
      recommend_tuning: ({ instance_id }) => this.recommend(instance_id),
      apply_tuning: ({ instance_id, settings }) => this.apply(instance_id, settings),
      undo_tuning: ({ instance_id }) => this.undo(instance_id),
    };
  }

  /** Forgets an instance that was deleted. */
  forget(instanceId: string): void {
    this.options.delete(instanceId);
    this.backups.delete(instanceId);
  }

  private report(): HardwareReportDto {
    return { detected: DETECTED, corrections: this.corrections, effective: effectiveHardware(DETECTED, this.corrections) };
  }

  private correct(correction: HardwareDto): HardwareReportDto {
    validateCorrection(correction);
    this.corrections = { ...correction, gpu_names: [...correction.gpu_names] };
    return this.report();
  }

  private stateOf(instance: InstanceDto): TuningState {
    if (!this.options.has(instance.id)) this.options.set(instance.id, instance.last_played === null ? null : { ...GAME_DEFAULTS });
    return { memory_mb: instance.memory_mb, jvm_arguments: instance.jvm_arguments, options: this.options.get(instance.id) ?? null };
  }

  private rows(instance: InstanceDto): { rows: RecommendationDto[]; tier: TuningReportDto['tier']; factors: TuningReportDto['factors']; hardware: HardwareDto } {
    const hardware = this.report().effective;
    const { tier, factors } = assess(hardware);
    const state = this.stateOf(instance);
    const wanted = recommendedValues(tier, hardware, state);
    const rows = SETTINGS.map((setting): RecommendationDto => {
      const current = currentValue(setting, state);
      const recommended = wanted[setting].value;
      const isApplicable = setting !== 'performance_mods' || instance.loader !== 'vanilla';
      const isSame = JSON.stringify(current) === JSON.stringify(recommended);
      return { setting, current, recommended, reason: wanted[setting].reason, is_applicable: isApplicable, is_change: isApplicable && !isSame };
    });
    return { rows, tier, factors, hardware };
  }

  private recommend(instanceId: string): TuningReportDto {
    const instance = this.host.instance(instanceId);
    const { rows, tier, factors, hardware } = this.rows(instance);
    const last = this.backups.get(instanceId)?.at(-1);
    return { hardware, tier, factors, recommendations: rows, last_backup: last ? { taken_at: last.takenAt } : null };
  }

  private apply(instanceId: string, settings: SettingDto[]): TuningAppliedDto {
    const instance = this.host.instance(instanceId);
    this.host.ensureIdle(instanceId);
    const ticked = this.rows(instance).rows.filter((row) => settings.includes(row.setting) && row.is_applicable);
    const mod_recipe = ticked.some((row) => row.setting === 'performance_mods') ? PERFORMANCE_RECIPE : null;
    const changes = ticked.filter((row) => row.is_change && row.setting !== 'performance_mods');
    if (changes.length === 0) return { settings: [], backup: null, mod_recipe };
    const backup: Backup = { takenAt: Math.floor(Date.now() / 1000), memory_mb: instance.memory_mb, jvm_arguments: [...instance.jvm_arguments], options: this.stateOf(instance).options };
    const options = { ...(backup.options ?? GAME_DEFAULTS) };
    for (const { setting, recommended } of changes) {
      if (recommended.kind === 'megabytes') instance.memory_mb = recommended.value;
      else if (recommended.kind === 'jvm_arguments') instance.jvm_arguments = [...recommended.value];
      else if (recommended.kind === 'chunks') options.render_distance = recommended.value;
      else if (recommended.kind === 'frames_per_second') options.max_fps = recommended.value;
      else if (recommended.kind === 'particles') options.particles = recommended.value;
      else if (recommended.kind === 'graphics') options.graphics = recommended.value;
      else throw error('app.unknown_error', { setting });
    }
    this.options.set(instanceId, options);
    this.backups.set(instanceId, [...(this.backups.get(instanceId) ?? []), backup]);
    return { settings: changes.map((row) => row.setting), backup: { taken_at: backup.takenAt }, mod_recipe };
  }

  private undo(instanceId: string): { taken_at: number } {
    const instance = this.host.instance(instanceId);
    this.host.ensureIdle(instanceId);
    const stack = this.backups.get(instanceId) ?? [];
    const backup = stack.pop();
    if (!backup) throw error('tuning.nothing_to_undo');
    instance.memory_mb = backup.memory_mb;
    instance.jvm_arguments = backup.jvm_arguments;
    this.options.set(instanceId, backup.options);
    return { taken_at: backup.takenAt };
  }
}
