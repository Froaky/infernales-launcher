import { describe, expect, it, vi } from 'vitest';

import { ApiError, type GameLogEvent, type LogLineDto } from '../../lib/api';
import { MAX_LOG_LINES } from './game-log';
import { GameConsoleStore, type ConsoleApi } from './game-console.store.svelte';

const line = (text: string, stream: LogLineDto['stream'] = 'stdout'): LogLineDto => ({ stream, text });

function setup(saved: LogLineDto[] = [], openInstanceFolder: ConsoleApi['openInstanceFolder'] = vi.fn(async () => {})) {
  let emit: (event: GameLogEvent) => void = () => {};
  let releaseRead: () => void = () => {};
  const api: ConsoleApi = {
    getGameLog: () => new Promise((resolve) => { releaseRead = () => resolve(saved); }),
    onGameLog: async (handler) => { emit = handler; return () => {}; },
    openInstanceFolder,
  };
  const copy = vi.fn(async (_text: string) => true);
  const store = new GameConsoleStore(api, copy);
  return {
    store, copy, openInstanceFolder,
    emit: (id: string, ...lines: LogLineDto[]) => emit({ instance_id: id, lines }),
    releaseRead: () => releaseRead(),
  };
}

describe('GameConsoleStore: copy and logs folder', () => {
  it('copies the lines of one instance as plain text', async () => {
    const { store, emit, copy } = setup();
    await store.start();
    emit('a', line('one'), line('two', 'stderr'));
    emit('b', line('other'));
    expect(await store.copyLog('a')).toBe(true);
    expect(copy).toHaveBeenCalledWith('one\ntwo');
  });

  it('says when the copy failed', async () => {
    const store = new GameConsoleStore(
      { getGameLog: async () => [], onGameLog: async () => () => {}, openInstanceFolder: async () => {} },
      async () => false,
    );
    expect(await store.copyLog('a')).toBe(false);
  });

  it('opens the logs folder of the instance', async () => {
    const { store, openInstanceFolder } = setup();
    await store.openLogsFolder('a');
    expect(openInstanceFolder).toHaveBeenCalledWith('a', 'logs');
    expect(store.openError).toBeNull();
  });

  it('keeps the error when the folder cannot be opened', async () => {
    const { store } = setup([], vi.fn(async () => { throw new ApiError('folder.unavailable'); }));
    await store.openLogsFolder('a');
    expect(store.openError?.code).toBe('folder.unavailable');
  });
});

describe('GameConsoleStore', () => {
  it('collects live lines per instance', async () => {
    const { store, emit } = setup();
    await store.start();
    emit('a', line('one'), line('two', 'stderr'));
    emit('b', line('other'));
    expect(store.linesOf('a').map((l) => l.text)).toEqual(['one', 'two']);
    expect(store.linesOf('a')[1]?.stream).toBe('stderr');
    expect(store.linesOf('b')).toHaveLength(1);
  });

  it('keeps at most 5000 lines per instance', async () => {
    const { store, emit } = setup();
    await store.start();
    emit('a', ...Array.from({ length: MAX_LOG_LINES + 10 }, (_, i) => line(String(i))));
    expect(store.linesOf('a')).toHaveLength(MAX_LOG_LINES);
    expect(store.linesOf('a')[0]?.text).toBe('10');
  });

  it('refills the console from the saved output when it is opened', async () => {
    const { store, releaseRead } = setup([line('saved 1'), line('saved 2')]);
    const restoring = store.restore('a');
    releaseRead();
    await restoring;
    expect(store.linesOf('a').map((l) => l.text)).toEqual(['saved 1', 'saved 2']);
  });

  it('does not lose lines that arrive while the saved output is being read', async () => {
    const { store, emit, releaseRead } = setup([line('saved')]);
    await store.start();
    const restoring = store.restore('a');
    emit('a', line('live'));
    releaseRead();
    await restoring;
    expect(store.linesOf('a').map((l) => l.text)).toEqual(['saved', 'live']);
    emit('a', line('after'));
    expect(store.linesOf('a')).toHaveLength(3);
  });

  it('listens only once however many times it is started', async () => {
    let listeners = 0;
    const store = new GameConsoleStore({
      getGameLog: async () => [],
      onGameLog: async () => { listeners += 1; return () => {}; },
      openInstanceFolder: async () => {},
    });
    await store.start();
    await store.start();
    expect(listeners).toBe(1);
  });
});
