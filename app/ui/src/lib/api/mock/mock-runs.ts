/**
 * Simulated long operations (staged progress, cancellation, failures) and games (state and
 * output). Development only; never in a production build.
 */
import { EVENTS } from '../contract';
import type { LogLineDto } from '../generated/LogLineDto';
import type { ModInstallReportDto } from '../generated/ModInstallReportDto';
import type { OperationOutcomeDto } from '../generated/OperationOutcomeDto';
import type { StageDto } from '../generated/StageDto';
import type { UiError } from '../generated/UiError';
import type { MockEvents } from './mock-backend';
import { GAME_LINES, STAGE_SIZES } from './mock-data';

const TICK_MS = 100;
const TICKS_PER_STAGE = 20;
const STARTING_MS = 600;
const LOG_INTERVAL_MS = 250;
const LOG_LIMIT = 5000;
/** The exit code Windows reports for a process that was ended from outside. */
const KILLED_EXIT_CODE = 1;

const wait = (milliseconds: number) =>
  new Promise<void>((resolve) => setTimeout(resolve, milliseconds));

/** What an operation must simulate. */
export interface RunPlan {
  readonly kind: 'install' | 'repair' | 'play';
  /** Already installed: only the play stage remains. */
  readonly isInstalled: boolean;
  /** Fail halfway through the first stage with this error. */
  readonly failure: UiError | undefined;
  /** The stages to show instead of the installation of the game (mods). */
  readonly stages?: ReadonlyArray<{ stage: StageDto; files: number; bytes: number }>;
  /** What `operation-finished` carries when it completes (mods). */
  readonly report?: ModInstallReportDto;
}

interface Running {
  readonly instanceId: string;
  isCancelled: boolean;
}

/** Install and play operations, at most one per instance. */
export class MockOperations {
  private readonly running = new Map<string, Running>();
  private counter = 0;

  constructor(private readonly events: MockEvents) {}

  /** Whether `instanceId` has an operation in progress. */
  isBusy(instanceId: string): boolean {
    return [...this.running.values()].some((run) => run.instanceId === instanceId);
  }

  /** Starts the simulation and returns its id; `onSuccess` runs before `completed`. */
  start(instanceId: string, plan: RunPlan, onSuccess: () => void): string {
    this.counter += 1;
    const operationId = `mock-op-${this.counter}`;
    const run: Running = { instanceId, isCancelled: false };
    this.running.set(operationId, run);
    void this.simulate(operationId, run, plan, onSuccess);
    return operationId;
  }

  /** Asks an operation to stop. */
  cancel(operationId: string): null {
    const run = this.running.get(operationId);
    if (!run) throw { code: 'operation.not_found', params: {} } satisfies UiError;
    run.isCancelled = true;
    return null;
  }

  private async simulate(id: string, run: Running, plan: RunPlan, onSuccess: () => void) {
    const stages = plan.stages ?? (plan.isInstalled ? [] : STAGE_SIZES);
    let outcome: OperationOutcomeDto = 'completed';
    let error: UiError | null = null;
    for (const [index, size] of stages.entries()) {
      const failure = index === 0 ? plan.failure : undefined;
      outcome = await this.runStage(id, run, size, failure);
      if (outcome !== 'completed') {
        error = outcome === 'failed' ? (failure ?? null) : null;
        break;
      }
    }
    if (outcome === 'completed' && plan.kind === 'play') {
      if (plan.isInstalled && plan.failure) {
        outcome = 'failed';
        error = plan.failure;
      } else {
        this.progress(id, run.instanceId, 'starting', 1, 1, 0);
        await wait(STARTING_MS);
      }
    }
    if (outcome === 'completed') onSuccess();
    this.running.delete(id);
    this.events.emit(EVENTS.operationFinished, {
      operation_id: id,
      instance_id: run.instanceId,
      outcome,
      error,
      mods: outcome === 'completed' ? (plan.report ?? null) : null,
    });
  }

  private async runStage(
    id: string,
    run: Running,
    size: { stage: StageDto; files: number; bytes: number },
    failure: UiError | undefined,
  ): Promise<OperationOutcomeDto> {
    for (let tick = 0; tick <= TICKS_PER_STAGE; tick += 1) {
      if (run.isCancelled) return 'cancelled';
      if (failure && tick === TICKS_PER_STAGE / 2) return 'failed';
      const ratio = tick / TICKS_PER_STAGE;
      this.progress(id, run.instanceId, size.stage, Math.round(size.files * ratio), size.files, Math.round(size.bytes * ratio), size.bytes);
      await wait(TICK_MS);
    }
    return 'completed';
  }

  private progress(
    id: string,
    instanceId: string,
    stage: StageDto,
    filesDone: number,
    filesTotal: number,
    bytesDone: number,
    bytesTotal = bytesDone,
  ): void {
    this.events.emit(EVENTS.operationProgress, {
      operation_id: id,
      instance_id: instanceId,
      stage,
      files_done: filesDone,
      files_total: filesTotal,
      bytes_done: bytesDone,
      bytes_total: bytesTotal,
      current: filesDone < filesTotal ? `shared/libraries/mock/file-${filesDone}.jar` : null,
    });
  }
}

interface Game {
  readonly lines: LogLineDto[];
  timer: ReturnType<typeof setInterval> | undefined;
}

/** Running games, at most one per instance. Their logs survive the game, as in the core. */
export class MockGames {
  private readonly games = new Map<string, Game>();
  private readonly logs = new Map<string, LogLineDto[]>();

  constructor(private readonly events: MockEvents) {}

  /** Whether the game of `instanceId` is running. */
  isRunning(instanceId: string): boolean {
    return this.games.has(instanceId);
  }

  /** Starts writing simulated output for `instanceId`. */
  start(instanceId: string): void {
    const lines: LogLineDto[] = [];
    const game: Game = { lines, timer: undefined };
    this.games.set(instanceId, game);
    this.logs.set(instanceId, lines);
    // Same order as the core: the process is created, then the operation finishes.
    this.events.emit(EVENTS.gameState, { instance_id: instanceId, state: 'starting', exit_code: null });
    this.events.emit(EVENTS.gameState, { instance_id: instanceId, state: 'running', exit_code: null });
    let next = 0;
    game.timer = setInterval(() => {
      const batch = [GAME_LINES[next % GAME_LINES.length], GAME_LINES[(next + 1) % GAME_LINES.length]]
        .filter((line): line is LogLineDto => line !== undefined);
      next += batch.length;
      lines.push(...batch);
      lines.splice(0, Math.max(0, lines.length - LOG_LIMIT));
      this.events.emit(EVENTS.gameLog, { instance_id: instanceId, lines: batch });
    }, LOG_INTERVAL_MS);
  }

  /** Ends the game of `instanceId`. */
  stop(instanceId: string): null {
    const game = this.games.get(instanceId);
    if (!game) throw { code: 'game.not_running', params: {} } satisfies UiError;
    clearInterval(game.timer);
    this.games.delete(instanceId);
    this.events.emit(EVENTS.gameState, {
      instance_id: instanceId,
      state: 'exited',
      exit_code: KILLED_EXIT_CODE,
    });
    return null;
  }

  /** The kept output of `instanceId`, oldest first. */
  log(instanceId: string): LogLineDto[] {
    return [...(this.logs.get(instanceId) ?? [])];
  }
}
