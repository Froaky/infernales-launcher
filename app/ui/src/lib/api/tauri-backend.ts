/**
 * The real backend: the Rust core through Tauri's IPC. The only file that imports Tauri.
 */
import { getVersion } from '@tauri-apps/api/app';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

import type { Backend, CommandName, Commands, EventPayloads, Unlisten } from './contract';
import type { EventName } from './generated/EventName';

/** Runs commands and listens to events in the desktop app. */
export const tauriBackend: Backend = {
  invoke<C extends CommandName>(command: C, args: Commands[C]['args']) {
    return invoke<Commands[C]['result']>(command, args);
  },
  appVersion: () => getVersion(),
  listen<E extends EventName>(event: E, handler: (payload: EventPayloads[E]) => void): Promise<Unlisten> {
    return listen<EventPayloads[E]>(event, (message) => handler(message.payload));
  },
};
