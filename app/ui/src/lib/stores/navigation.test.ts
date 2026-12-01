import { describe, expect, it } from 'vitest';

import { NavigationStore } from './navigation.svelte';

describe('NavigationStore', () => {
  it('starts in the library, which counts as opened', () => {
    const navigation = new NavigationStore();
    expect(navigation.section).toBe('library');
    expect(navigation.hasOpened('library')).toBe(true);
    expect(navigation.hasOpened('mods')).toBe(false);
  });

  it('remembers every section that was opened', () => {
    const navigation = new NavigationStore();
    navigation.go('mods');
    navigation.go('library');
    expect(navigation.section).toBe('library');
    expect(navigation.hasOpened('mods')).toBe(true);
    expect(navigation.hasOpened('settings')).toBe(false);
  });
});
