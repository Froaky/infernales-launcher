import { describe, expect, it, vi } from 'vitest';

import { ApiError } from '../../lib/api';
import type { GameStateEvent, OperationFinishedEvent, OperationProgressEvent } from '../../lib/api';
import { PlayStore, type PlayApi } from './play.store.svelte';

/** A fake core: records the handlers so a test can send events to the store. */
function fakeCore(overrides: Partial<PlayApi> = {}) {
  const handlers = {
    progress: (_: OperationProgressEvent) => {},
    finished: (_: OperationFinishedEvent) => {},
    game: (_: GameStateEvent) => {},
  };
  const api: PlayApi = {
    playInstance: async () => 'op-1',
    repairInstance: async () => 'op-1',
    cancelOperation: async () => {},
    stopGame: async () => {},
    onOperationProgress: async (handler) => { handlers.progress = handler; return () => {}; },
    onOperationFinished: async (handler) => { handlers.finished = handler; return () => {}; },
    onGameState: async (handler) => { handlers.game = handler; return () => {}; },
    ...overrides,
  };
  return { api, handlers };
}

const progressEvent: OperationProgressEvent = {
  operation_id: 'op-1', instance_id: 'a', stage: 'downloading_java',
  files_done: 1, files_total: 2, bytes_done: 10, bytes_total: 20, current: 'x',
};

describe('PlayStore', () => {
  it('follows a play from the first byte to the running game', async () => {
    const { api, handlers } = fakeCore();
    const store = new PlayStore(() => {}, api);
    await store.start();
    await store.play('a');
    expect(store.stateOf('a')).toMatchObject({ phase: 'preparing', operationId: 'op-1' });

    handlers.progress(progressEvent);
    expect(store.stateOf('a')).toMatchObject({ progress: { stage: 'downloading_java' } });
    expect(store.isBusy('a')).toBe(true);

    handlers.game({ instance_id: 'a', state: 'running', exit_code: null });
    handlers.finished({ operation_id: 'op-1', instance_id: 'a', outcome: 'completed', error: null, mods: null });
    expect(store.stateOf('a').phase).toBe('running');

    handlers.game({ instance_id: 'a', state: 'exited', exit_code: 0 });
    expect(store.stateOf('a')).toEqual({ phase: 'exited', exitCode: 0, wasClosedByPlayer: false });
    expect(store.isBusy('a')).toBe(false);
  });

  it('keeps the state of each instance apart', async () => {
    const { api, handlers } = fakeCore();
    const store = new PlayStore(() => {}, api);
    await store.start();
    await store.play('a');
    handlers.progress({ ...progressEvent, instance_id: 'b', operation_id: 'op-9' });
    expect(store.stateOf('b').phase).toBe('idle');
  });

  it('asks for an account when it is missing and plays again once it is saved', async () => {
    const playInstance = vi.fn()
      .mockRejectedValueOnce(new ApiError('account.missing'))
      .mockResolvedValueOnce('op-2');
    const { api } = fakeCore({ playInstance });
    let continueAfterSave: () => void = () => {};
    const store = new PlayStore((afterSave) => { continueAfterSave = afterSave; }, api);

    await store.play('a');
    expect(store.stateOf('a').phase).toBe('idle');

    continueAfterSave();
    await vi.waitFor(() => expect(store.stateOf('a')).toMatchObject({ phase: 'preparing', operationId: 'op-2' }));
    expect(playInstance).toHaveBeenCalledTimes(2);
  });

  it('shows the error when the core rejects the request', async () => {
    const { api } = fakeCore({ playInstance: async () => { throw new ApiError('game.already_running'); } });
    const store = new PlayStore(() => {}, api);
    await store.play('a');
    expect(store.stateOf('a')).toMatchObject({ phase: 'failed', error: { code: 'game.already_running' } });
  });

  it('does not start a second play while one is in progress', async () => {
    const playInstance = vi.fn(async () => 'op-1');
    const { api } = fakeCore({ playInstance });
    const store = new PlayStore(() => {}, api);
    await store.play('a');
    await store.play('a');
    expect(playInstance).toHaveBeenCalledTimes(1);
  });

  it('cancels the running operation by its id', async () => {
    const cancelOperation = vi.fn(async () => {});
    const { api } = fakeCore({ cancelOperation });
    const store = new PlayStore(() => {}, api);
    await store.play('a');
    await store.cancel('a');
    expect(cancelOperation).toHaveBeenCalledWith('op-1');
    expect(store.stateOf('a')).toMatchObject({ isCancelling: true });
  });

  it('stops the game through the core', async () => {
    const stopGame = vi.fn(async () => {});
    const { api } = fakeCore({ stopGame });
    const store = new PlayStore(() => {}, api);
    await store.closeGame('a');
    expect(stopGame).toHaveBeenCalledWith('a');
  });

  it('tells when a game opens, once', async () => {
    const { api, handlers } = fakeCore();
    const onGameStarted = vi.fn();
    const store = new PlayStore(() => {}, api, onGameStarted);
    await store.start();
    handlers.game({ instance_id: 'a', state: 'running', exit_code: null });
    handlers.finished({ operation_id: 'op-1', instance_id: 'a', outcome: 'completed', error: null, mods: null });
    expect(onGameStarted).toHaveBeenCalledTimes(1);
  });

  it('asks for an account when the core ends the play with account.missing', async () => {
    const { api, handlers } = fakeCore();
    let continueAfterSave: () => void = () => {};
    const store = new PlayStore((afterSave) => { continueAfterSave = afterSave; }, api);
    await store.start();
    await store.play('a');
    handlers.finished({
      operation_id: 'op-1', instance_id: 'a', outcome: 'failed', mods: null,
      error: { code: 'account.missing', params: {} },
    });
    expect(store.stateOf('a').phase).toBe('idle');
    continueAfterSave();
    await vi.waitFor(() => expect(store.stateOf('a').phase).toBe('preparing'));
  });

  it('shows the error when playing a damaged instance is refused', async () => {
    const { api } = fakeCore({ playInstance: async () => { throw new ApiError('instance.corrupt'); } });
    const store = new PlayStore(() => {}, api);
    await store.play('a');
    expect(store.stateOf('a')).toMatchObject({ phase: 'failed', error: { code: 'instance.corrupt' } });
  });

  it('repairs with the same stages and ends as repaired, without asking for an account', async () => {
    const askForAccount = vi.fn();
    const repairInstance = vi.fn(async () => 'op-1');
    const { api, handlers } = fakeCore({ repairInstance });
    const store = new PlayStore(askForAccount, api);
    await store.start();
    await store.repair('a');
    expect(repairInstance).toHaveBeenCalledWith('a');
    expect(store.stateOf('a')).toMatchObject({ phase: 'preparing', operation: 'repair', operationId: 'op-1' });
    expect(store.isBusy('a')).toBe(true);

    handlers.progress(progressEvent);
    expect(store.stateOf('a')).toMatchObject({ progress: { stage: 'downloading_java' } });
    handlers.finished({ operation_id: 'op-1', instance_id: 'a', outcome: 'completed', error: null, mods: null });
    expect(store.stateOf('a')).toEqual({ phase: 'repaired' });
    expect(store.isBusy('a')).toBe(false);
    expect(askForAccount).not.toHaveBeenCalled();
  });

  it('cancels a repair like a play', async () => {
    const cancelOperation = vi.fn(async () => {});
    const { api, handlers } = fakeCore({ cancelOperation });
    const store = new PlayStore(() => {}, api);
    await store.start();
    await store.repair('a');
    await store.cancel('a');
    expect(cancelOperation).toHaveBeenCalledWith('op-1');
    handlers.finished({ operation_id: 'op-1', instance_id: 'a', outcome: 'cancelled', error: null, mods: null });
    expect(store.stateOf('a').phase).toBe('idle');
  });

  it('retries a failed repair as a repair and a failed play as a play', async () => {
    const repairInstance = vi.fn(async () => 'op-1');
    const playInstance = vi.fn(async () => 'op-2');
    const { api, handlers } = fakeCore({ repairInstance, playInstance });
    const store = new PlayStore(() => {}, api);
    await store.start();
    await store.repair('a');
    handlers.finished({ operation_id: 'op-1', instance_id: 'a', outcome: 'failed', error: { code: 'download.interrupted', params: {} }, mods: null });
    await store.retry('a');
    expect(repairInstance).toHaveBeenCalledTimes(2);
    expect(playInstance).not.toHaveBeenCalled();

    await store.start();
    await store.play('b');
    await store.retry('b');
    expect(playInstance).toHaveBeenCalledWith('b');
  });

  it('shows a repair that the core refuses at once as failed', async () => {
    const { api } = fakeCore({
      repairInstance: async () => {
        throw new ApiError('operation.already_running', { instance_id: 'a' });
      },
    });
    const store = new PlayStore(() => {}, api);
    await store.repair('a');
    expect(store.stateOf('a')).toMatchObject({ phase: 'failed', error: { code: 'operation.already_running' } });
  });
});
