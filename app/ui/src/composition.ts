/**
 * Builds the stores once and shares them. This is the only place that decides which store
 * talks to which; components import what they need from here.
 */
import { AccountStore } from './features/account/account.store.svelte';

/** The offline account and its dialog. */
export const account = new AccountStore();
