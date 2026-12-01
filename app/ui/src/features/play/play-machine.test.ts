import { describe, expect, it } from 'vitest';

import type { OperationFinishedEvent, OperationProgressEvent } from '../../lib/api';
import {
  canRequestPlay,
  IDLE,
  isBusy,
  progressFraction,
  reducePlay,
  type PlayEvent,
  type PlayState,
} from './play-machine';

const INSTANCE = 'abc';

function progress(overrides: Partial<OperationProgressEvent> = {}): PlayEvent {
  return {
    type: 'progress',
    event: {
      operation_id: 'op-1', instance_id: INSTANCE, stage: 'downloading_version',
      files_done: 1, files_total: 4, bytes_done: 50, bytes_total: 200, current: 'a.jar',
      ...overrides,
    },
  };
}

function finished(overrides: Partial<OperationFinishedEvent> = {}): PlayEvent {
  return {
    type: 'finished',
    event: { operation_id: 'op-1', instance_id: INSTANCE, outcome: 'completed', error: null, mods: null, ...overrides },
  };
}

function run(events: PlayEvent[], from: PlayState = IDLE): PlayState {
  return events.reduce(reducePlay, from);
}

describe('reducePlay', () => {
  it('goes from idle to preparing when play is requested', () => {
    expect(run([{ type: 'requested', operation: 'play' }]).phase).toBe('preparing');
  });

  it('ignores a second request while preparing', () => {
    const preparing = run([{ type: 'requested', operation: 'play' }]);
    expect(run([{ type: 'requested', operation: 'play' }], preparing)).toBe(preparing);
  });

  it('follows progress and learns the operation id from it', () => {
    const state = run([{ type: 'requested', operation: 'play' }, progress()]);
    expect(state).toMatchObject({ phase: 'preparing', operationId: 'op-1' });
  });

  it('ignores progress of another operation', () => {
    const state = run([{ type: 'requested', operation: 'play' }, { type: 'accepted', operationId: 'op-1' }, progress({ operation_id: 'op-2' })]);
    expect(state).toMatchObject({ phase: 'preparing', progress: null });
  });

  it('waits for the game after the operation completes, then shows it running', () => {
    const state = run([
      { type: 'requested', operation: 'play' }, progress(), finished(),
    ]);
    expect(state.phase).toBe('launching');
    const running = reducePlay(state, { type: 'game-state', event: { instance_id: INSTANCE, state: 'running', exit_code: null } });
    expect(running.phase).toBe('running');
  });

  it('keeps running when the game reports it before the operation completes', () => {
    const state = run([
      { type: 'requested', operation: 'play' }, progress(),
      { type: 'game-state', event: { instance_id: INSTANCE, state: 'starting', exit_code: null } },
      { type: 'game-state', event: { instance_id: INSTANCE, state: 'running', exit_code: null } },
      finished(),
    ]);
    expect(state.phase).toBe('running');
  });

  it('returns to idle when the operation is cancelled', () => {
    const state = run([
      { type: 'requested', operation: 'play' }, progress(), { type: 'cancel-requested' }, finished({ outcome: 'cancelled' }),
    ]);
    expect(state).toEqual(IDLE);
  });

  it('marks cancelling only once the operation id is known', () => {
    const early = run([{ type: 'requested', operation: 'play' }, { type: 'cancel-requested' }]);
    expect(early).toMatchObject({ isCancelling: false });
    const late = run([{ type: 'requested', operation: 'play' }, progress(), { type: 'cancel-requested' }]);
    expect(late).toMatchObject({ isCancelling: true });
  });

  it('keeps the error of a failed operation', () => {
    const error = { code: 'download.interrupted', params: { file: 'x.jar' } };
    const state = run([{ type: 'requested', operation: 'play' }, progress(), finished({ outcome: 'failed', error })]);
    expect(state).toEqual({ phase: 'failed', error });
  });

  it('uses the generic error when a failure comes without one', () => {
    const state = run([{ type: 'requested', operation: 'play' }, finished({ outcome: 'failed', error: null })]);
    expect(state).toMatchObject({ phase: 'failed', error: { code: 'app.unknown_error' } });
  });

  it('fails when the core rejects the request', () => {
    const error = { code: 'game.already_running', params: {} };
    expect(run([{ type: 'requested', operation: 'play' }, { type: 'rejected', error }])).toEqual({ phase: 'failed', error });
  });

  it('goes back to idle when dismissed after a missing account', () => {
    expect(run([{ type: 'requested', operation: 'play' }, { type: 'dismissed' }])).toEqual(IDLE);
  });

  it('does not dismiss a running game', () => {
    const running = run([{ type: 'game-state', event: { instance_id: INSTANCE, state: 'running', exit_code: null } }]);
    expect(reducePlay(running, { type: 'dismissed' })).toBe(running);
  });

  it('remembers when the player closed the game themself', () => {
    const state = run([
      { type: 'game-state', event: { instance_id: INSTANCE, state: 'running', exit_code: null } },
      { type: 'close-requested' },
      { type: 'game-state', event: { instance_id: INSTANCE, state: 'exited', exit_code: 1 } },
    ]);
    expect(state).toEqual({ phase: 'exited', exitCode: 1, wasClosedByPlayer: true });
  });

  it('ignores a close request when the game is not running', () => {
    expect(run([{ type: 'close-requested' }])).toEqual(IDLE);
  });

  it('reports the exit code of a game that ended', () => {
    const state = run([
      { type: 'game-state', event: { instance_id: INSTANCE, state: 'running', exit_code: null } },
      { type: 'game-state', event: { instance_id: INSTANCE, state: 'exited', exit_code: 0 } },
    ]);
    expect(state).toEqual({ phase: 'exited', exitCode: 0, wasClosedByPlayer: false });
    expect(canRequestPlay(state)).toBe(true);
  });
});

describe('isBusy', () => {
  it('blocks installing and deleting while preparing, launching or running', () => {
    expect(isBusy(run([{ type: 'requested', operation: 'play' }]))).toBe(true);
    expect(isBusy({ phase: 'launching' })).toBe(true);
    expect(isBusy({ phase: 'running', isClosing: false })).toBe(true);
    expect(isBusy(IDLE)).toBe(false);
    expect(isBusy({ phase: 'exited', exitCode: 0, wasClosedByPlayer: false })).toBe(false);
  });
});

describe('progressFraction', () => {
  const base = { operation_id: 'o', instance_id: 'i', stage: 'downloading_java', current: null } as const;

  it('uses bytes when the core knows the total', () => {
    expect(progressFraction({ ...base, files_done: 0, files_total: 10, bytes_done: 25, bytes_total: 100 })).toBe(0.25);
  });

  it('falls back to files when there are no bytes', () => {
    expect(progressFraction({ ...base, files_done: 5, files_total: 10, bytes_done: 0, bytes_total: 0 })).toBe(0.5);
  });

  it('is unknown without totals or progress', () => {
    expect(progressFraction({ ...base, files_done: 0, files_total: 0, bytes_done: 0, bytes_total: 0 })).toBeNull();
    expect(progressFraction(null)).toBeNull();
  });

  it('never goes over 1', () => {
    expect(progressFraction({ ...base, files_done: 0, files_total: 0, bytes_done: 9, bytes_total: 3 })).toBe(1);
  });

  it('ends a repair as repaired instead of launching a game', () => {
    const state = run([{ type: 'requested', operation: 'repair' }, progress(), finished()]);
    expect(state).toEqual({ phase: 'repaired' });
    expect(isBusy(state)).toBe(false);
    expect(canRequestPlay(state)).toBe(true);
  });

  it('remembers what a preparing operation does', () => {
    expect(run([{ type: 'requested', operation: 'repair' }])).toMatchObject({ phase: 'preparing', operation: 'repair' });
    expect(run([{ type: 'requested', operation: 'play' }])).toMatchObject({ phase: 'preparing', operation: 'play' });
  });

  it('clears the repaired notice when dismissed, and fails a repair like a play', () => {
    expect(run([{ type: 'dismissed' }], { phase: 'repaired' })).toEqual(IDLE);
    const error = { code: 'download.interrupted', params: { file: 'a.jar' } };
    const state = run([{ type: 'requested', operation: 'repair' }, progress(), finished({ outcome: 'failed', error })]);
    expect(state).toEqual({ phase: 'failed', error });
  });

  it('returns to idle when a repair is cancelled', () => {
    const state = run([
      { type: 'requested', operation: 'repair' }, progress(), { type: 'cancel-requested' }, finished({ outcome: 'cancelled' }),
    ]);
    expect(state).toEqual(IDLE);
  });
});
