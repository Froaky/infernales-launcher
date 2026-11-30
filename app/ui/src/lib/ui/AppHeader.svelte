<script lang="ts">
  import type { Snippet } from 'svelte';

  import logo from '../../assets/logo.svg';
  import { t } from '../i18n';

  /** Sections of the app. Only the library exists so far; the others are placeholders. */
  const TABS = ['library', 'mods', 'servers', 'my_pc', 'settings'] as const;
  const ACTIVE_TAB = 'library';

  /** `trailing` is the account chip, which belongs to a feature and is passed in. */
  let { trailing }: { trailing?: Snippet } = $props();
</script>

<header>
  <div class="franja"></div>
  <div class="bar">
    <div class="brand"><img src={logo} alt="" width="28" height="28" />{t('app.name')}</div>
    <nav class="tabs" aria-label={t('nav.label')}>
      {#each TABS as tab (tab)}
        {@const isActive = tab === ACTIVE_TAB}
        <button
          type="button"
          aria-current={isActive ? 'page' : undefined}
          disabled={!isActive}
        >
          {t(`nav.${tab}`)}
          {#if !isActive}<small class="soon">{t('common.soon')}</small>{/if}
        </button>
      {/each}
    </nav>
    <div class="trailing">{@render trailing?.()}</div>
  </div>
</header>

<style>
  .bar { display: flex; align-items: center; gap: 20px; padding: 0 16px; height: 58px; background: var(--s1); border-bottom: 1px solid var(--line); }
  .brand { display: flex; align-items: center; gap: 9px; font-family: var(--f-display); font-weight: 900; font-size: 26px; }
  .tabs { display: flex; gap: 4px; height: 100%; }
  .tabs button { display: flex; white-space: nowrap; align-items: center; gap: 6px; border: 0; background: none; padding: 0 12px; color: var(--muted); font-weight: 600; border-bottom: 3px solid transparent; margin-top: 3px; cursor: pointer; }
  .tabs button[aria-current='page'] { color: var(--text); border-bottom-color: var(--poncho); }
  .tabs button:disabled { cursor: default; }
  .soon { font-size: 11px; font-weight: 600; padding: 1px 6px; border-radius: 3px; background: var(--s2); color: var(--muted); }
  .trailing { margin-left: auto; flex: none; }
  /* Narrow window: the "Soon" labels stay for screen readers but stop taking room. */
  @media (max-width: 1100px) {
    .soon { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); white-space: nowrap; }
  }
</style>
