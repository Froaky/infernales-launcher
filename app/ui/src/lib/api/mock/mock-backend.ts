/**
 * An in-memory simulation of the Rust core, to build screens in a plain browser
 * (`VITE_MOCK_API=1 npm run dev`). Development only; never in a production build.
 *
 * It follows the contract of `../contract.ts`: same commands, same events, same error codes.
 * Errors on demand, from the browser console or the address bar:
 * - `infernalesMock.failNext('play_instance', 'download.interrupted', { file: 'x.jar' })`
 * - `?mockFail=install_instance:download.hash_mismatch,set_account:storage.failed`
 * A failing install or play fails halfway through its first stage, as the real one would.
 */
import type { Backend, CommandName, Commands, EventPayloads, Unlisten } from '../contract';
import type { EventName } from '../generated/EventName';
import type { UiError } from '../generated/UiError';
import { MockCore } from './mock-core';

type Handler = (payload: never) => void;

/** Delivers events to the listeners registered through `listen`. */
export class MockEvents {
  private readonly listeners = new Map<EventName, Set<Handler>>();

  /** Sends `payload` to every listener of `event`. */
  emit<E extends EventName>(event: E, payload: EventPayloads[E]): void {
    for (const handler of this.listeners.get(event) ?? []) {
      (handler as (payload: EventPayloads[E]) => void)(payload);
    }
  }

  /** Registers `handler` until the returned function is called. */
  add<E extends EventName>(event: E, handler: (payload: EventPayloads[E]) => void): Unlisten {
    const handlers = this.listeners.get(event) ?? new Set<Handler>();
    handlers.add(handler as Handler);
    this.listeners.set(event, handlers);
    return () => handlers.delete(handler as Handler);
  }
}

/** Errors the next call of a command must fail with. */
export class MockFailures {
  private readonly pending = new Map<CommandName, UiError>();

  /** Makes the next call of `command` fail with `code`. */
  failNext(command: CommandName, code: string, params: Record<string, string> = {}): void {
    this.pending.set(command, { code, params });
  }

  /** The error for this call of `command`, if one was asked for; it is used up. */
  take(command: CommandName): UiError | undefined {
    const error = this.pending.get(command);
    this.pending.delete(command);
    return error;
  }

  /** Reads `?mockFail=command:code,…` from the address bar. */
  loadFromAddress(search: string): void {
    const spec = new URLSearchParams(search).get('mockFail') ?? '';
    for (const entry of spec.split(',').filter(Boolean)) {
      const [command, code] = entry.split(':');
      if (command && code) this.failNext(command as CommandName, code);
    }
  }
}

const ANSWER_DELAY_MS = 120;

/** The version the simulation reports; it is not a real release. */
const MOCK_APP_VERSION = '0.0.0-simulated';

const wait = (milliseconds: number) =>
  new Promise<void>((resolve) => setTimeout(resolve, milliseconds));

declare global {
  // Development helper reachable from the browser console.
  var infernalesMock: MockFailures | undefined;
}

/** Creates the simulated backend and exposes `infernalesMock` in the console. */
export function createMockBackend(): Backend {
  const events = new MockEvents();
  const failures = new MockFailures();
  failures.loadFromAddress(globalThis.location?.search ?? '');
  globalThis.infernalesMock = failures;
  const core = new MockCore(events, failures);
  console.info('[api] simulated backend active (VITE_MOCK_API=1); see lib/api/mock');

  return {
    async invoke<C extends CommandName>(
      command: C,
      args: Commands[C]['args'],
    ): Promise<Commands[C]['result']> {
      await wait(ANSWER_DELAY_MS);
      return core.run(command, args);
    },
    appVersion: async () => MOCK_APP_VERSION,
    async listen(event, handler) {
      return events.add(event, handler);
    },
  };
}

