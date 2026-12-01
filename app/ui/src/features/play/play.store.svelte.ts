import {
  ApiError,
  cancelOperation,
  onGameState,
  onOperationFinished,
  onOperationProgress,
  playInstance,
  repairInstance,
  stopGame,
  type GameStateEvent,
  type OperationFinishedEvent,
  type OperationId,
  type OperationProgressEvent,
  type Unlisten,
} from '../../lib/api';
import {
  canRequestPlay,
  IDLE,
  isBusy,
  reducePlay,
  type PlayEvent,
  type PlayOperation,
  type PlayState,
} from './play-machine';

/** What the store needs from the core; the real functions by default, fakes in tests. */
export interface PlayApi {
  playInstance(instanceId: string): Promise<OperationId>;
  repairInstance(instanceId: string): Promise<OperationId>;
  cancelOperation(operationId: OperationId): Promise<void>;
  stopGame(instanceId: string): Promise<void>;
  onOperationProgress(handler: (event: OperationProgressEvent) => void): Promise<Unlisten>;
  onOperationFinished(handler: (event: OperationFinishedEvent) => void): Promise<Unlisten>;
  onGameState(handler: (event: GameStateEvent) => void): Promise<Unlisten>;
}

const realApi: PlayApi = {
  playInstance, repairInstance, cancelOperation, stopGame, onOperationProgress, onOperationFinished, onGameState,
};

const MISSING_ACCOUNT = 'account.missing';

function toUiError(failure: unknown): { code: string; params: Readonly<Record<string, string>> } {
  return failure instanceof ApiError
    ? { code: failure.code, params: failure.params }
    : { code: 'app.unknown_error', params: {} };
}

/** The "play" flow of every instance, driven by the events of the core. */
export class PlayStore {
  private states = $state<Readonly<Record<string, PlayState>>>({});
  private isListening = false;
  /** What each instance did last, so "Retry" repeats a repair as a repair. */
  private readonly lastOperation = new Map<string, PlayOperation>();

  /**
   * @param askForAccount Opens the account dialog; the given action runs once a name is saved.
   * @param onGameStarted Runs when a game opens, so the list can show its new "last played".
   */
  constructor(
    private readonly askForAccount: (afterSave: () => void) => void,
    private readonly api: PlayApi = realApi,
    private readonly onGameStarted: () => void = () => {},
  ) {}

  /** The flow state of `instanceId`. */
  stateOf(instanceId: string): PlayState {
    return this.states[instanceId] ?? IDLE;
  }

  /** Whether `instanceId` is installing or has its game open, so it cannot be deleted. */
  isBusy(instanceId: string): boolean {
    return isBusy(this.stateOf(instanceId));
  }

  /** Starts listening to the events of the core. Safe to call more than once. */
  async start(): Promise<void> {
    if (this.isListening) return;
    this.isListening = true;
    await Promise.all([
      this.api.onOperationProgress((event) => this.dispatch(event.instance_id, { type: 'progress', event })),
      this.api.onOperationFinished((event) => this.finish(event)),
      this.api.onGameState((event) => this.dispatch(event.instance_id, { type: 'game-state', event })),
    ]);
  }

  /** Installs what is missing and starts the game; asks for an account first if there is none. */
  async play(instanceId: string): Promise<void> {
    await this.request(instanceId, 'play');
  }

  /** Checks every file of the instance and downloads again what is damaged. No account needed. */
  async repair(instanceId: string): Promise<void> {
    await this.request(instanceId, 'repair');
  }

  /** Repeats whatever the instance did last (a play unless it was a repair). */
  async retry(instanceId: string): Promise<void> {
    await this.request(instanceId, this.lastOperation.get(instanceId) ?? 'play');
  }

  private async request(instanceId: string, operation: PlayOperation): Promise<void> {
    if (!canRequestPlay(this.stateOf(instanceId))) return;
    this.lastOperation.set(instanceId, operation);
    this.dispatch(instanceId, { type: 'requested', operation });
    try {
      const operationId =
        operation === 'repair'
          ? await this.api.repairInstance(instanceId)
          : await this.api.playInstance(instanceId);
      this.dispatch(instanceId, { type: 'accepted', operationId });
    } catch (failure) {
      const error = toUiError(failure);
      if (operation === 'play' && error.code === MISSING_ACCOUNT) {
        this.dispatch(instanceId, { type: 'dismissed' });
        this.askForAccount(() => void this.play(instanceId));
        return;
      }
      this.dispatch(instanceId, { type: 'rejected', error });
    }
  }

  // Without an account the core accepts the play and then ends it at once with `account.missing`.
  private finish(event: OperationFinishedEvent): void {
    const id = event.instance_id;
    const before = this.stateOf(id);
    const wasWaiting = before.phase === 'preparing' && before.operation === 'play';
    this.dispatch(id, { type: 'finished', event });
    if (wasWaiting && event.outcome === 'failed' && event.error?.code === MISSING_ACCOUNT) {
      this.dispatch(id, { type: 'dismissed' });
      this.askForAccount(() => void this.play(id));
    }
  }

  /** Asks the core to stop the installation of `instanceId`. */
  async cancel(instanceId: string): Promise<void> {
    const state = this.stateOf(instanceId);
    if (state.phase !== 'preparing' || state.operationId === null) return;
    this.dispatch(instanceId, { type: 'cancel-requested' });
    try {
      await this.api.cancelOperation(state.operationId);
    } catch {
      // The operation already finished: its own `finished` event settles the state.
    }
  }

  /** Ends the game of `instanceId`. The `exited` event that follows settles the state. */
  async closeGame(instanceId: string): Promise<void> {
    this.dispatch(instanceId, { type: 'close-requested' });
    try {
      await this.api.stopGame(instanceId);
    } catch {
      // The game was not running any more: the state follows its own events.
    }
  }

  /** Clears a finished or failed result so the instance shows "Play" again. */
  dismiss(instanceId: string): void {
    this.dispatch(instanceId, { type: 'dismissed' });
  }

  private dispatch(instanceId: string, event: PlayEvent): void {
    const previous = this.stateOf(instanceId);
    const next = reducePlay(previous, event);
    this.states = { ...this.states, [instanceId]: next };
    if (previous.phase !== 'running' && next.phase === 'running') this.onGameStarted();
  }
}
