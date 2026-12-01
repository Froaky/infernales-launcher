/**
 * Sample data of the simulated backend. Development only; never in a production build.
 */
import type { InstanceDto } from '../generated/InstanceDto';
import type { InstanceLimitsDto } from '../generated/InstanceLimitsDto';
import type { LogLineDto } from '../generated/LogLineDto';
import type { StageDto } from '../generated/StageDto';
import type { VersionDto } from '../generated/VersionDto';

/** The same limits the core enforces. */
export const MOCK_LIMITS: InstanceLimitsDto = {
  default_memory_mb: 8192,
  min_memory_mb: 512,
  max_memory_mb: 12288,
  total_memory_mb: 16384,
  recommended_memory_mb: 8192,
  max_name_length: 32,
  max_jvm_arguments: 32,
  max_jvm_argument_length: 256,
  min_window_side: 320,
  max_window_side: 16384,
};

/** Versions the simulated catalog knows. */
export const MOCK_VERSIONS: VersionDto[] = [
  { id: '26.3', kind: 'release' },
  { id: '1.21.4', kind: 'release' },
  { id: '1.20.1', kind: 'release' },
  { id: '1.18.2', kind: 'release' },
  { id: '1.16.5', kind: 'release' },
  { id: '1.12.2', kind: 'release' },
  { id: '1.7.10', kind: 'release' },
  { id: '25w14a', kind: 'snapshot' },
  { id: 'b1.7.3', kind: 'old_beta' },
  { id: 'a1.2.6', kind: 'old_alpha' },
];

const DAY_SECONDS = 86_400;
const NOW_SECONDS = Math.floor(Date.now() / 1000);

/** Instances present when the page loads. */
export function initialInstances(): InstanceDto[] {
  return [
    {
      id: '3f9a0c1d2e4b5a69',
      name: 'Survival',
      version: '1.20.1',
      loader: 'vanilla',
      loader_version: null,
      memory_mb: 4096,
      jvm_arguments: [],
      display: { mode: 'game_default' },
      created_at: NOW_SECONDS - 30 * DAY_SECONDS,
      last_played: NOW_SECONDS - DAY_SECONDS,
    },
    {
      id: '5c0ffee5deadbeef',
      name: 'Rendimiento',
      version: '1.20.1',
      loader: 'fabric',
      loader_version: '0.20.1',
      memory_mb: 4096,
      jvm_arguments: [],
      display: { mode: 'game_default' },
      created_at: NOW_SECONDS - 10 * DAY_SECONDS,
      last_played: NOW_SECONDS - 2 * DAY_SECONDS,
    },
    {
      id: '7b1e2d3c4f5a6b7c',
      name: 'Nostalgia (1.7.10)',
      version: '1.7.10',
      loader: 'vanilla',
      loader_version: null,
      memory_mb: 2048,
      jvm_arguments: [],
      display: { mode: 'game_default' },
      created_at: NOW_SECONDS - 3 * DAY_SECONDS,
      last_played: null,
    },
  ];
}

/** An instance whose `instance.json` the simulated core cannot read. */
export const BROKEN_INSTANCE_ID = '00badc0ffee0dead';

/** Files and bytes each simulated stage downloads. */
export const STAGE_SIZES: ReadonlyArray<{ stage: StageDto; files: number; bytes: number }> = [
  { stage: 'downloading_version', files: 120, bytes: 140 * 1024 * 1024 },
  { stage: 'downloading_java', files: 60, bytes: 150 * 1024 * 1024 },
  { stage: 'extracting_natives', files: 4, bytes: 0 },
];

/** Lines the simulated game writes, in a loop. */
export const GAME_LINES: LogLineDto[] = [
  { stream: 'stdout', text: '[Client thread/INFO]: Setting user: Steve' },
  { stream: 'stdout', text: '[Client thread/INFO]: LWJGL Version: 2.9.1' },
  { stream: 'stdout', text: '[Client thread/INFO]: Reloading ResourceManager: Default' },
  { stream: 'stderr', text: '[Sound Library Loader/WARN]: Sound device not found, retrying' },
  { stream: 'stdout', text: '[Sound Library Loader/INFO]: Sound engine started' },
  { stream: 'stdout', text: '[Client thread/INFO]: Created: 1024x512 textures-atlas' },
];
