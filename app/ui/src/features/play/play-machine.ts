import type {
  GameStateEvent,
  OperationFinishedEvent,
  OperationProgressEvent,
  UiError,
} from '../../lib/api';

/** What the operation of an instance does: install and open the game, or check every file again. */
export type PlayOperation = 'play' | 'repair';

/**
 * Where the "play" flow of one instance is. Pure: the store feeds it the events of the
 * contract and shows whatever state comes out.
 */
export type PlayState =
  | { readonly phase: 'idle' }
  /** Installing what is missing. `operationId` is unknown until the core answers or reports. */
  | {
      readonly phase: 'preparing';
      readonly operation: PlayOperation;
      readonly operationId: string | null;
      readonly progress: OperationProgressEvent | null;
      readonly isCancelling: boolean;
    }
  /** A repair finished: every file was checked and the damaged ones downloaded again. */
  | { readonly phase: 'repaired' }
  /** The game process was created; waiting for it to report that it runs. */
  | { readonly phase: 'launching' }
  /** `isClosing`: the player asked to close the game and the core has not confirmed it yet. */
  | { readonly phase: 'running'; readonly isClosing: boolean }
  /** `wasClosedByPlayer`: the exit followed the player's own request, so its code is no news. */
  | { readonly phase: 'exited'; readonly exitCode: number | null; readonly wasClosedByPlayer: boolean }
  | { readonly phase: 'failed'; readonly error: UiError };

/** What can happen to the flow. */
export type PlayEvent =
  | { readonly type: 'requested'; readonly operation: PlayOperation }
  | { readonly type: 'accepted'; readonly operationId: string }
  | { readonly type: 'rejected'; readonly error: UiError }
  | { readonly type: 'cancel-requested' }
  | { readonly type: 'close-requested' }
  | { readonly type: 'dismissed' }
  | { readonly type: 'progress'; readonly event: OperationProgressEvent }
  | { readonly type: 'finished'; readonly event: OperationFinishedEvent }
  | { readonly type: 'game-state'; readonly event: GameStateEvent };

/** The state of an instance nobody has played in this session. */
export const IDLE: PlayState = { phase: 'idle' };

const UNKNOWN_ERROR: UiError = { code: 'app.unknown_error', params: {} };

/** Whether a new play can start from `state`. */
export function canRequestPlay(state: PlayState): boolean {
  return state.phase === 'idle' || state.phase === 'exited' || state.phase === 'failed' || state.phase === 'repaired';
}

/** Whether the instance is being installed or its game is open: it cannot be deleted then. */
export function isBusy(state: PlayState): boolean {
  return state.phase === 'preparing' || state.phase === 'launching' || state.phase === 'running';
}

/** How much of the current stage is done, from 0 to 1; `null` when the core gave no totals. */
export function progressFraction(progress: OperationProgressEvent | null): number | null {
  if (!progress) return null;
  if (progress.bytes_total > 0) return clamp(progress.bytes_done / progress.bytes_total);
  if (progress.files_total > 0) return clamp(progress.files_done / progress.files_total);
  return null;
}

function clamp(fraction: number): number {
  return Math.min(1, Math.max(0, fraction));
}

/** The next state after `event`. An event that makes no sense in `state` changes nothing. */
export function reducePlay(state: PlayState, event: PlayEvent): PlayState {
  switch (event.type) {
    case 'requested':
      return canRequestPlay(state)
        ? { phase: 'preparing', operation: event.operation, operationId: null, progress: null, isCancelling: false }
        : state;
    case 'accepted':
      return state.phase === 'preparing' && state.operationId === null
        ? { ...state, operationId: event.operationId }
        : state;
    case 'rejected':
      return state.phase === 'preparing' ? { phase: 'failed', error: event.error } : state;
    case 'cancel-requested':
      return state.phase === 'preparing' && state.operationId !== null
        ? { ...state, isCancelling: true }
        : state;
    case 'close-requested':
      return state.phase === 'running' ? { phase: 'running', isClosing: true } : state;
    case 'dismissed':
      return state.phase === 'running' || state.phase === 'launching' ? state : IDLE;
    case 'progress':
      return reduceProgress(state, event.event);
    case 'finished':
      return reduceFinished(state, event.event);
    case 'game-state':
      return reduceGameState(state, event.event);
  }
}

/** Whether an event about `operationId` belongs to the operation `state` is following. */
function isOwnOperation(state: PlayState, operationId: string): boolean {
  return state.phase === 'preparing' && (state.operationId === null || state.operationId === operationId);
}

function reduceProgress(state: PlayState, event: OperationProgressEvent): PlayState {
  if (state.phase !== 'preparing' || !isOwnOperation(state, event.operation_id)) return state;
  return { ...state, operationId: event.operation_id, progress: event };
}

function reduceFinished(state: PlayState, event: OperationFinishedEvent): PlayState {
  if (state.phase !== 'preparing' || !isOwnOperation(state, event.operation_id)) return state;
  switch (event.outcome) {
    case 'completed':
      return state.operation === 'repair' ? { phase: 'repaired' } : { phase: 'launching' };
    case 'cancelled':
      return IDLE;
    case 'failed':
      return { phase: 'failed', error: event.error ?? UNKNOWN_ERROR };
  }
}

// The core creates the process before it reports the operation as finished, so `running`
// can arrive while the flow is still `preparing`; the late `completed` is then ignored.
function reduceGameState(state: PlayState, event: GameStateEvent): PlayState {
  switch (event.state) {
    case 'starting':
      return state;
    case 'running':
      return state.phase === 'running' ? state : { phase: 'running', isClosing: false };
    case 'exited':
      return {
        phase: 'exited',
        exitCode: event.exit_code,
        wasClosedByPlayer: state.phase === 'running' && state.isClosing,
      };
  }
}
