/**
 * Builds the stores once and shares them. This is the only place that decides which store
 * talks to which; components import what they need from here.
 */
import { AccountStore } from './features/account/account.store.svelte';
import { DeleteInstanceStore } from './features/delete-instance/delete-instance.store.svelte';
import { GameConsoleStore } from './features/game-console/game-console.store.svelte';
import { LibraryStore } from './features/library/library.store.svelte';
import { PlayStore } from './features/play/play.store.svelte';

/** The offline account and its dialog. */
export const account = new AccountStore();

/** The list of instances. */
export const library = new LibraryStore();

/** The output of the games. */
export const gameConsole = new GameConsoleStore();

/** The play flow; asks for an account when missing and refreshes "last played" when a game opens. */
export const play = new PlayStore(
  (afterSave) => account.openDialog(afterSave),
  undefined,
  () => void library.refresh(),
);

/** The delete confirmation; a busy instance cannot be deleted. */
export const deleteInstance = new DeleteInstanceStore(
  (instanceId) => play.isBusy(instanceId),
  () => void library.refresh(),
);
