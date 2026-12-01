import type { Tab } from '../ui/AppHeader.svelte';

/** Which section of the app is open, and which of the lazy ones were opened at least once. */
export class NavigationStore {
  section = $state<Tab>('library');
  private opened = $state<ReadonlySet<Tab>>(new Set<Tab>(['library']));

  /** Opens `tab`. A section keeps its state once it was opened, so going back finds it as it was. */
  go(tab: Tab): void {
    this.section = tab;
    this.opened = new Set([...this.opened, tab]);
  }

  /** Whether `tab` was opened already, so its screen is loaded and mounted. */
  hasOpened(tab: Tab): boolean {
    return this.opened.has(tab);
  }
}
